//! Les cas d'usage de l'entité : proposer une constitution, y consentir (story E1.1).
//!
//! Ordre (architecture § 3) : forme (type servi, vocabulaire, version, concordance type ↔ charge) ;
//! droits, une première fois, sous le seul plafond du rôle : habilitation relue par `jti`, avec la
//! portée de la commande et la règle de nature tirée de la table des actes, puis révocations
//! (ADR-012) ; entrées du flux et repli de l'entité ; droits, une seconde fois, sous le plafond de
//! l'entité ; idempotence par `message_id`, lue **après** les entrées pour qu'un message traité
//! entre-temps ne revienne pas en refus ; décision du domaine ; enveloppe du fait (`cause` = la
//! commande) ; scellé (ADR-011) ; ajout de l'entrée et du message traité, ensemble. Une commande → un
//! fait, dont la charge est celle de la commande.

use std::sync::Arc;

use entite_domain::regles::exige_personne;
use entite_domain::{Acte, Decision, DecisionId, Entite, EntiteId, ErreurDomaine};
use kongruenz_contrat as contrat;
use kongruenz_contrat::vocabulaires::{
    ErreurTableTranche, VERSION_COURANTE, table_vocabulaires_entite,
};
use kongruenz_kernel::audit::{EntreeAudit, ErreurAudit, Signataire, sceller};
use kongruenz_kernel::enveloppe::{Enveloppe, MessageId};
use kongruenz_kernel::event_store::{StreamId, Version};
use kongruenz_kernel::faits::{ErreurMagasin, MagasinAudit, MessageTraite};
use kongruenz_kernel::habilitation::{
    ErreurHabilitation, Exigence, Habilitations, Niveau, Plafonds, Portee,
    relire_et_verifier_revocations,
};
use kongruenz_kernel::idempotence::reconnaitre;
use kongruenz_kernel::revocation::Revocations;
use kongruenz_kernel::time::{Clock, OccurredAt};
use kongruenz_kernel::vocabulaire::{ErreurVocabulaire, TableVocabulaires};
use thiserror::Error;
use uuid::Uuid;

use crate::commande::{CommandeRecue, entite_visee, uuid};
use crate::portees::{acte_de, fait_de, portee_exigee};
use crate::repli;

/// Refus d'une commande, ou échec technique. Ne porte jamais la charge ni le jeton.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ErreurCommande {
    #[error(transparent)]
    Habilitation(#[from] ErreurHabilitation),
    #[error(transparent)]
    Vocabulaire(#[from] ErreurVocabulaire),
    #[error("type d'événement soumis comme commande")]
    PasUneCommande,
    #[error("charge hors forme")]
    SchemaInvalide,
    #[error(transparent)]
    Domaine(#[from] ErreurDomaine),
    #[error("conflit de version")]
    ConflitDeVersion,
    #[error("signataire indisponible")]
    SignataireIndisponible,
    #[error("magasin d'audit indisponible")]
    Magasin,
    #[error("chaîne d'audit illisible")]
    ChaineIllisible,
}

impl ErreurCommande {
    /// Le code de refus du contrat 0.5.0 (table des refus) ; `None` pour une panne technique.
    #[must_use]
    pub const fn code(self) -> Option<contrat::CodeRefus> {
        use contrat::CodeRefus as C;
        match self {
            Self::Habilitation(h) => C::depuis_habilitation(h),
            Self::Vocabulaire(
                ErreurVocabulaire::TypeInconnu | ErreurVocabulaire::VersionInconnue,
            ) => Some(C::TypeInconnu),
            Self::Vocabulaire(ErreurVocabulaire::VocabulaireIncompatible)
            | Self::PasUneCommande => Some(C::VocabulaireIncompatible),
            Self::Vocabulaire(ErreurVocabulaire::ChargeIncompatible)
            | Self::SchemaInvalide
            | Self::Domaine(ErreurDomaine::ConstitutionIncoherente) => Some(C::SchemaInvalide),
            Self::Domaine(ErreurDomaine::NatureNonAdmise) => Some(C::NatureNonAdmise),
            Self::Domaine(ErreurDomaine::ObjetInconnu) => Some(C::ObjetInconnu),
            Self::Domaine(ErreurDomaine::SansTitre) => Some(C::SansTitre),
            Self::Domaine(ErreurDomaine::ObjetExistant) | Self::ConflitDeVersion => {
                Some(C::ConflitDeVersion)
            }
            Self::SignataireIndisponible => Some(C::SignataireIndisponible),
            Self::Magasin | Self::ChaineIllisible => None,
            Self::Domaine(ErreurDomaine::ObjetClos) => Some(C::ObjetClos),
            Self::Domaine(ErreurDomaine::VoixDejaExprimee) => Some(C::VoixDejaExprimee),
            Self::Domaine(ErreurDomaine::TitreDejaOuvert) => Some(C::TitreDejaOuvert),
            Self::Domaine(ErreurDomaine::OrganeInadmis) => Some(C::OrganeInadmis),
        }
    }
}

impl From<ErreurAudit> for ErreurCommande {
    fn from(e: ErreurAudit) -> Self {
        match e {
            ErreurAudit::VersionInattendue { .. } => Self::ConflitDeVersion,
            ErreurAudit::FluxDifferent => Self::ChaineIllisible,
            ErreurAudit::Serialisation => Self::SchemaInvalide,
            ErreurAudit::Signataire(_) => Self::SignataireIndisponible,
        }
    }
}

impl From<ErreurMagasin> for ErreurCommande {
    fn from(e: ErreurMagasin) -> Self {
        match e {
            ErreurMagasin::ConflitDeVersion { .. } => Self::ConflitDeVersion,
            ErreurMagasin::Illisible => Self::ChaineIllisible,
            ErreurMagasin::DejaTraite | ErreurMagasin::Indisponible => Self::Magasin,
        }
    }
}

/// Niveau exigé et plafond du rôle. Le plafond de l'entité n'est pas ici : il est relu de
/// l'agrégat replié (architecture § 2.6), jamais une constante ni un champ de l'enveloppe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Politique {
    pub niveau_requis: Niveau,
    pub plafond_role: Niveau,
}

impl Default for Politique {
    /// Les valeurs de la tranche (architecture § 3, table des portées).
    fn default() -> Self {
        Self {
            niveau_requis: Niveau(1),
            plafond_role: Niveau(3),
        }
    }
}

/// Nom du flux d'une entité (contrat 0.5.0, A-2).
pub const FLUX: &str = "entite.entite";

/// Le flux d'une entité : `entite.entite`, identifiant `entite_id`.
#[must_use]
pub fn flux(entite_id: Uuid) -> StreamId {
    StreamId::new(FLUX, entite_id)
}

/// Les cas d'usage de l'OS d'entité.
pub struct ServiceEntite {
    magasin: Arc<dyn MagasinAudit>,
    habilitations: Arc<dyn Habilitations>,
    revocations: Arc<dyn Revocations>,
    signataire: Arc<dyn Signataire>,
    horloge: Arc<dyn Clock>,
    table: TableVocabulaires,
    politique: Politique,
}

impl std::fmt::Debug for ServiceEntite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ServiceEntite")
            .field("politique", &self.politique)
            .finish_non_exhaustive()
    }
}

impl ServiceEntite {
    /// Assemble les cas d'usage sur leurs ports.
    ///
    /// # Errors
    /// Si la table des vingt-deux types ne se construit pas (impossible par construction ; testé au
    /// contrat).
    pub fn new(
        magasin: Arc<dyn MagasinAudit>,
        habilitations: Arc<dyn Habilitations>,
        revocations: Arc<dyn Revocations>,
        signataire: Arc<dyn Signataire>,
        horloge: Arc<dyn Clock>,
        politique: Politique,
    ) -> Result<Self, ErreurTableTranche> {
        Ok(Self {
            magasin,
            habilitations,
            revocations,
            signataire,
            horloge,
            table: table_vocabulaires_entite()?,
            politique,
        })
    }

    /// Traite une commande et rend son accusé (contrat : `Accuse`).
    ///
    /// # Errors
    /// Un refus typé ([`ErreurCommande::code`]) ou une panne technique.
    pub async fn executer(&self, c: CommandeRecue) -> Result<contrat::Accuse, ErreurCommande> {
        let env = &c.enveloppe;
        let maintenant = self.horloge.now();
        self.table.verifier_message(env, &c.charge)?;
        if !env.vocabulaire().est_commande() {
            return Err(ErreurCommande::PasUneCommande);
        }
        let acte = contrat::TypeMessage::depuis_noyau(env.type_message())
            .and_then(acte_de)
            .ok_or(ErreurVocabulaire::TypeInconnu)?;
        let id = uuid(entite_visee(&c.charge).ok_or(ErreurCommande::SchemaInvalide)?)?;
        if id != env.agregat_id() {
            return Err(ErreurCommande::SchemaInvalide);
        }
        // Avant toute lecture : un porteur sans droit n'apprend rien du flux, pas même qu'il est
        // illisible.
        let role = self.politique.plafond_role;
        let du_role = Plafonds { role, entite: role };
        self.juger_droits(env, acte, du_role, maintenant).await?;
        let entrees = self.magasin.charger(&flux(id)).await?;
        let existante = repli::entite(id, &entrees)?;
        // Le plafond de l'entité vient de l'agrégat.
        let de_l_entite = self.plafonds(existante.as_ref(), &c.charge);
        self.juger_droits(env, acte, de_l_entite, maintenant)
            .await?;
        if let Some(a) = self.deja_traite(&c).await? {
            return Ok(a);
        }
        match decider(&c, id, existante.as_ref())? {
            Some(version) => self.sans_effet(&c, &entrees, version).await,
            None => {
                self.enregistrer(&c, &entrees, fait_de(acte), maintenant)
                    .await
            }
        }
    }

    /// Juge les droits de l'émetteur pour `acte`, sous `plafonds`, puis ses révocations.
    async fn juger_droits(
        &self,
        env: &Enveloppe,
        acte: Acte,
        plafonds: Plafonds,
        maintenant: OccurredAt,
    ) -> Result<(), ErreurCommande> {
        let exigence = Exigence {
            portee: Portee::try_from(portee_exigee(acte))
                .map_err(|_| ErreurCommande::SchemaInvalide)?,
            niveau_requis: self.politique.niveau_requis,
            personne_seulement: exige_personne(acte),
        };
        relire_et_verifier_revocations(
            self.habilitations.as_ref(),
            self.revocations.as_ref(),
            env,
            &exigence,
            plafonds,
            maintenant,
        )
        .await?;
        Ok(())
    }

    /// Les plafonds de la chaîne (architecture § 2.6) : celui de l'entité est relu de l'agrégat ; tant
    /// qu'elle n'existe pas, c'est celui que la constitution propose, et pour une entité inconnue
    /// celui du rôle, le domaine refusant ensuite.
    fn plafonds(&self, existante: Option<&Entite>, charge: &contrat::Charge) -> Plafonds {
        let role = self.politique.plafond_role;
        let entite = match (existante, charge) {
            (Some(e), _) => e.plafond(),
            (None, contrat::Charge::ProposerConstitution(c)) => repli::plafond(c.plafond),
            (None, _) => role,
        };
        Plafonds { role, entite }
    }

    /// Marque la commande traitée et rend l'accusé du fait de version `version`, qui tient déjà
    /// l'acte.
    async fn sans_effet(
        &self,
        c: &CommandeRecue,
        entrees: &[EntreeAudit],
        version: Version,
    ) -> Result<contrat::Accuse, ErreurCommande> {
        let commande = c.enveloppe.message_id();
        let tenu = entrees
            .iter()
            .find(|e| e.version() == version)
            .ok_or(ErreurCommande::ChaineIllisible)?;
        let accuse = accuse_de(commande, tenu)?;
        match self.magasin.marquer(traite(c, &accuse)?).await {
            Ok(()) => Ok(contrat::Accuse {
                doublon: true,
                ..accuse
            }),
            Err(ErreurMagasin::DejaTraite) => self.deja_traite_ou_panne(c).await,
            Err(e) => Err(e.into()),
        }
    }

    /// Scelle le fait de type `type_fait` et l'ajoute avec le message traité.
    async fn enregistrer(
        &self,
        c: &CommandeRecue,
        entrees: &[EntreeAudit],
        type_fait: contrat::TypeMessage,
        maintenant: OccurredAt,
    ) -> Result<contrat::Accuse, ErreurCommande> {
        let commande = c.enveloppe.message_id();
        let derniere = entrees.last();
        let version = derniere.map_or(Version::INITIAL, EntreeAudit::version);
        let env = enveloppe_du_fait(&c.enveloppe, type_fait, version.next(), maintenant)?;
        let entree = sceller(derniere, env, &c.charge, self.signataire.as_ref()).await?;
        let accuse = accuse_de(commande, &entree)?;
        match self.magasin.ajouter(entree, traite(c, &accuse)?).await {
            Ok(()) => Ok(accuse),
            Err(ErreurMagasin::DejaTraite) => self.deja_traite_ou_panne(c).await,
            Err(e) => Err(e.into()),
        }
    }

    /// L'accusé d'une commande déjà traitée, marqué doublon ; un conflit si le message est celui d'une
    /// autre personne ou d'une autre demande, ou si son origine ne se lit pas (SEC-011).
    async fn deja_traite(
        &self,
        c: &CommandeRecue,
    ) -> Result<Option<contrat::Accuse>, ErreurCommande> {
        self.magasin
            .deja_traite(c.enveloppe.message_id())
            .await?
            .map(|octets| {
                reconnaitre::<_, contrat::Accuse>(&octets, &c.enveloppe, &c.charge)
                    .map(|a| contrat::Accuse { doublon: true, ..a })
                    .ok_or(ErreurCommande::ConflitDeVersion)
            })
            .transpose()
    }

    /// L'accusé d'une commande traitée par une écriture concurrente du même message.
    async fn deja_traite_ou_panne(
        &self,
        c: &CommandeRecue,
    ) -> Result<contrat::Accuse, ErreurCommande> {
        self.deja_traite(c).await?.ok_or(ErreurCommande::Magasin)
    }

    /// L'état replié d'une entité.
    ///
    /// # Errors
    /// Magasin indisponible ; chaîne illisible.
    pub async fn entite(&self, id: Uuid) -> Result<Option<Entite>, ErreurCommande> {
        repli::entite(id, &self.magasin.charger(&flux(id)).await?)
    }
}

/// La décision du domaine : `None` pour un nouveau fait, sinon la version du fait qui tient déjà
/// l'acte.
fn decider(
    c: &CommandeRecue,
    id: Uuid,
    existante: Option<&Entite>,
) -> Result<Option<Version>, ErreurCommande> {
    let env = &c.enveloppe;
    let nature = env.nature_acteur();
    match &c.charge {
        contrat::Charge::ProposerConstitution(ch) => {
            let constitution = repli::constitution(ch)?;
            Entite::proposer_constitution(
                existante,
                nature,
                EntiteId::from_uuid(id),
                constitution,
            )?;
            Ok(None)
        }
        contrat::Charge::ConsentirConstitution(_) => {
            match Entite::consentir_constitution(existante, env.acteur(), nature)? {
                Decision::Fait(_) => Ok(None),
                Decision::SansEffet { version } => Ok(Some(version)),
            }
        }
        contrat::Charge::ProposerDecision(ch) => {
            Entite::proposer_decision(existante, env.acteur(), nature, &repli::proposition(ch)?)?;
            Ok(None)
        }
        contrat::Charge::Voter(ch) => {
            match Entite::voter(
                existante,
                env.acteur(),
                nature,
                DecisionId::from_uuid(uuid(&ch.decision_id)?),
                repli::titre(&ch.titre)?,
                repli::valeur(ch.voix),
            )? {
                Decision::Fait(_) => Ok(None),
                Decision::SansEffet { version } => Ok(Some(version)),
            }
        }
        contrat::Charge::ConstaterResultat(ch) => {
            Entite::constater_resultat(
                existante,
                env.acteur(),
                nature,
                DecisionId::from_uuid(uuid(&ch.decision_id)?),
                repli::titre(&ch.titre)?,
                repli::resultat(ch.resultat),
            )?;
            Ok(None)
        }
        _ => Err(ErreurVocabulaire::TypeInconnu.into()),
    }
}

/// Le message traité d'une commande : son accusé, avec son origine.
fn traite(c: &CommandeRecue, accuse: &contrat::Accuse) -> Result<MessageTraite, ErreurCommande> {
    MessageTraite::garder(&c.enveloppe, &c.charge, accuse)
        .map_err(|_| ErreurCommande::SchemaInvalide)
}

/// L'accusé du fait audité `entree`, causé par la commande `commande`.
fn accuse_de(commande: MessageId, entree: &EntreeAudit) -> Result<contrat::Accuse, ErreurCommande> {
    let id = |u: Uuid| {
        contrat::IdUuid::try_from(u.to_string()).map_err(|_| ErreurCommande::ChaineIllisible)
    };
    Ok(contrat::Accuse {
        message_id: id(commande.0)?,
        fait_id: id(entree.enveloppe.message_id().0)?,
        flux_type: contrat::FluxType::Entite,
        flux_id: id(entree.enveloppe.agregat_id())?,
        version: std::num::NonZeroU64::new(entree.version().0)
            .ok_or(ErreurCommande::ChaineIllisible)?,
        hash_entree: contrat::Empreinte::try_from(entree.hash_entree.to_string())
            .map_err(|_| ErreurCommande::ChaineIllisible)?,
        doublon: false,
    })
}

/// L'enveloppe du fait causé par la commande `commande` : même acteur, nature, rôle, jeton et
/// trace ; `cause` = la commande.
///
/// # Errors
/// [`ErreurCommande::SchemaInvalide`] si l'enveloppe ne se construit pas.
fn enveloppe_du_fait(
    commande: &Enveloppe,
    type_fait: contrat::TypeMessage,
    version: Version,
    maintenant: OccurredAt,
) -> Result<Enveloppe, ErreurCommande> {
    Enveloppe::constructeur()
        .message_id(MessageId::new())
        .type_message(
            type_fait
                .vers_noyau(VERSION_COURANTE)
                .map_err(|_| ErreurCommande::SchemaInvalide)?,
        )
        .vocabulaire(type_fait.vocabulaire().into())
        .survenu_le(maintenant)
        .agregat_id(commande.agregat_id())
        .agregat_version(version)
        .acteur(commande.acteur().clone())
        .nature_acteur(commande.nature_acteur())
        .role(commande.role().clone())
        .jeton_id(commande.jeton_id().clone())
        .trace_id(commande.trace_id().clone())
        .cause(commande.message_id())
        .construire()
        .map_err(|_| ErreurCommande::SchemaInvalide)
}
