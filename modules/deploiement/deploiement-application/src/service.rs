//! Les cas d'usage du déploiement consenti : un traitement par commande (architecture § 2), sur le
//! modèle de l'OS d'associé.
//!
//! Ordre : forme (type du déploiement, vocabulaire, charge du type) ; habilitation relue par
//! `jti`, revérifiée avec la portée de la commande et la règle de nature tirée de la table des
//! actes, puis confrontée aux révocations (ADR-012) ; idempotence par `message_id` (le même
//! message rend le même accusé) ; repli de la demande, décision du domaine ; enveloppe du fait
//! (`cause` = la commande) ; scellé (haché et signé, ADR-011) ; ajout au magasin d'audit avec le
//! message traité, ensemble. Une commande → un fait, dont la charge est celle de la commande.
//!
//! Après l'ajout, le fait est remis aux abonnés du processus ([`ServiceDeploiement::abonner`]) :
//! la vue des demandes (story L.3b). L'exécutant ne s'abonne pas : il lit la vue par la route et
//! vérifie la chaîne (story L.4 ; attente-l3b, L3b-1).

use std::sync::Arc;

use deploiement_domain::{Decision, Demande, ErreurDomaine};
use kongruenz_contrat as contrat;
use kongruenz_contrat::vocabulaires::{
    ErreurTableTranche, VERSION_COURANTE, table_vocabulaires_deploiement,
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

use crate::commande::{CommandeRecue, demande_visee, uuid};
use crate::portees::{acte_de, fait_de, personne_seulement, portee_exigee};
use crate::repli;
use crate::vue::AbonneDemandes;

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
    /// Le code de refus du contrat 0.4.0 ; `None` pour une panne technique. Les refus propres au
    /// déploiement ont leur code depuis la version 0.4.0 (attente-l2, L2-5, option 2 décidée par
    /// le PO le 2026-12-14 ; attente-l3b, L3b-3).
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
            | Self::Domaine(ErreurDomaine::RevisionHorsForme) => Some(C::SchemaInvalide),
            Self::Domaine(ErreurDomaine::NatureNonAdmise) => Some(C::NatureNonAdmise),
            Self::Domaine(ErreurDomaine::MemeDemandeur) => Some(C::MemeDemandeur),
            Self::Domaine(ErreurDomaine::CibleDifferente) => Some(C::CibleDifferente),
            Self::Domaine(ErreurDomaine::NonAutorisee) => Some(C::NonAutorisee),
            Self::Domaine(ErreurDomaine::ObjetInconnu) => Some(C::ObjetInconnu),
            Self::Domaine(ErreurDomaine::ObjetClos) => Some(C::ObjetClos),
            Self::Domaine(ErreurDomaine::ObjetExistant) | Self::ConflitDeVersion => {
                Some(C::ConflitDeVersion)
            }
            Self::SignataireIndisponible => Some(C::SignataireIndisponible),
            Self::Magasin | Self::ChaineIllisible => None,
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

/// Niveau exigé et plafonds appliqués : mêmes valeurs que l'OS d'associé, jetons machine compris
/// (attente-l2, L2-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Politique {
    pub niveau_requis: Niveau,
    pub plafonds: Plafonds,
}

impl Default for Politique {
    fn default() -> Self {
        Self {
            niveau_requis: Niveau(1),
            plafonds: Plafonds {
                role: Niveau(3),
                entite: Niveau(3),
            },
        }
    }
}

/// Nom du flux d'une demande.
pub const FLUX: &str = "deploiement.demande";

/// Le flux d'une demande : `deploiement.demande`, identifiant `demande_id`.
#[must_use]
pub fn flux(demande_id: Uuid) -> StreamId {
    StreamId::new(FLUX, demande_id)
}

/// Les cas d'usage du déploiement consenti.
pub struct ServiceDeploiement {
    magasin: Arc<dyn MagasinAudit>,
    habilitations: Arc<dyn Habilitations>,
    revocations: Arc<dyn Revocations>,
    signataire: Arc<dyn Signataire>,
    horloge: Arc<dyn Clock>,
    politique: Politique,
    table: TableVocabulaires,
    abonnes: Vec<Arc<dyn AbonneDemandes>>,
}

impl std::fmt::Debug for ServiceDeploiement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ServiceDeploiement")
            .field("politique", &self.politique)
            .finish_non_exhaustive()
    }
}

impl ServiceDeploiement {
    /// Assemble les cas d'usage sur leurs ports.
    ///
    /// # Errors
    /// Si la table des huit types ne se construit pas (impossible par construction ; testé au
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
            politique,
            table: table_vocabulaires_deploiement()?,
            abonnes: Vec::new(),
        })
    }

    /// Abonne `abonne` aux faits écrits par ces cas d'usage, remis après leur ajout au magasin.
    pub fn abonner(&mut self, abonne: Arc<dyn AbonneDemandes>) {
        self.abonnes.push(abonne);
    }

    /// Traite une commande et rend son accusé (contrat : `Accuse`).
    ///
    /// # Errors
    /// Un refus typé ([`ErreurCommande::code`]) ou une panne technique.
    pub async fn executer(&self, c: CommandeRecue) -> Result<contrat::Accuse, ErreurCommande> {
        let env = &c.enveloppe;
        // Forme : un type du déploiement, son vocabulaire, une charge du type, une commande.
        self.table.verifier_message(env, &c.charge)?;
        if !env.vocabulaire().est_commande() {
            return Err(ErreurCommande::PasUneCommande);
        }
        let acte = contrat::TypeMessage::depuis_noyau(env.type_message())
            .and_then(acte_de)
            .ok_or(ErreurCommande::PasUneCommande)?;
        let portee = portee_exigee(&c.charge).ok_or(ErreurCommande::SchemaInvalide)?;
        // Droits : relus par `jti`, revérifiés avec la portée de la commande et la nature exigée
        // par la table des actes, puis confrontés aux révocations.
        let maintenant = self.horloge.now();
        let exigence = Exigence {
            portee: Portee::try_from(portee).map_err(|_| ErreurCommande::SchemaInvalide)?,
            niveau_requis: self.politique.niveau_requis,
            personne_seulement: personne_seulement(acte),
        };
        relire_et_verifier_revocations(
            self.habilitations.as_ref(),
            self.revocations.as_ref(),
            env,
            &exigence,
            self.politique.plafonds,
            maintenant,
        )
        .await?;
        // Idempotence : le même message rend le même accusé.
        if let Some(a) = self.deja_traite(&c).await? {
            return Ok(a);
        }
        let id = uuid(demande_visee(&c.charge).ok_or(ErreurCommande::SchemaInvalide)?)?;
        if id != env.agregat_id() {
            return Err(ErreurCommande::SchemaInvalide);
        }
        let entrees = self.magasin.charger(&flux(id)).await?;
        let existante = repli::demande(&entrees)?;
        let decision = decider(&c, existante.as_ref())?;
        self.conclure(&c, &entrees, decision.map(|()| fait_de(acte)), maintenant)
            .await
    }

    /// Scelle et ajoute le fait décidé, ou rend l'accusé du fait qui tient déjà l'acte.
    async fn conclure(
        &self,
        c: &CommandeRecue,
        entrees: &[EntreeAudit],
        decision: Decision<contrat::TypeMessage>,
        maintenant: OccurredAt,
    ) -> Result<contrat::Accuse, ErreurCommande> {
        let commande = c.enveloppe.message_id();
        match decision {
            Decision::SansEffet { version } => {
                let tenu = entrees
                    .iter()
                    .find(|e| e.version() == version)
                    .ok_or(ErreurCommande::ChaineIllisible)?;
                let accuse = accuse_de(commande, tenu, false)?;
                match self.magasin.marquer(traite(c, &accuse)?).await {
                    Ok(()) => Ok(contrat::Accuse {
                        doublon: true,
                        ..accuse
                    }),
                    Err(ErreurMagasin::DejaTraite) => self.deja_traite_ou_panne(c).await,
                    Err(e) => Err(e.into()),
                }
            }
            Decision::Fait(type_fait) => {
                let version = entrees
                    .last()
                    .map_or(Version::INITIAL, EntreeAudit::version);
                let env = enveloppe_du_fait(&c.enveloppe, type_fait, version.next(), maintenant)?;
                let entree =
                    sceller(entrees.last(), env, &c.charge, self.signataire.as_ref()).await?;
                let accuse = accuse_de(commande, &entree, false)?;
                let publiee = entree.clone();
                match self.magasin.ajouter(entree, traite(c, &accuse)?).await {
                    Ok(()) => {
                        for a in &self.abonnes {
                            a.recevoir(&publiee);
                        }
                        Ok(accuse)
                    }
                    Err(ErreurMagasin::DejaTraite) => self.deja_traite_ou_panne(c).await,
                    Err(e) => Err(e.into()),
                }
            }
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

    /// L'état replié d'une demande.
    ///
    /// # Errors
    /// Magasin indisponible ; chaîne illisible.
    pub async fn demande(&self, id: Uuid) -> Result<Option<Demande>, ErreurCommande> {
        repli::demande(&self.magasin.charger(&flux(id)).await?)
    }
}

/// La décision du domaine pour une commande, sur la demande repliée.
fn decider(c: &CommandeRecue, existante: Option<&Demande>) -> Result<Decision<()>, ErreurCommande> {
    let env = &c.enveloppe;
    let nature = env.nature_acteur();
    let acteur = env.acteur();
    let d = match &c.charge {
        contrat::Charge::Demander(ch) => {
            Demande::demander(existante, acteur, nature, repli::cible_demandee(ch)?)
                .map(Decision::Fait)?
        }
        contrat::Charge::Autoriser(ch) => {
            Demande::autoriser(existante, acteur, nature, repli::cible_autorisee(ch)?)?
        }
        contrat::Charge::ConstaterApplication(ch) => Demande::constater_application(
            existante,
            nature,
            repli::revision(&ch.revision)?,
            repli::substrat(ch.substrat),
        )
        .map(Decision::Fait)?,
        contrat::Charge::ConstaterEchec(ch) => Demande::constater_echec(
            existante,
            nature,
            repli::substrat(ch.substrat),
            repli::motif(ch.motif),
        )
        .map(Decision::Fait)?,
        contrat::Charge::Proposer(_)
        | contrat::Charge::Consentir(_)
        | contrat::Charge::Objecter(_)
        | contrat::Charge::Signaler(_)
        | contrat::Charge::DeciderEscalade(_)
        | contrat::Charge::ProposerConstitution(_)
        | contrat::Charge::ConsentirConstitution(_)
        | contrat::Charge::AdmettreMembre(_)
        | contrat::Charge::RetirerMembre(_)
        | contrat::Charge::OuvrirMandat(_)
        | contrat::Charge::CloreMandat(_)
        | contrat::Charge::ReecrireForme(_)
        | contrat::Charge::DurcirPlafond(_)
        | contrat::Charge::ProposerDecision(_)
        | contrat::Charge::Voter(_)
        | contrat::Charge::ConstaterResultat(_) => {
            return Err(ErreurCommande::Vocabulaire(ErreurVocabulaire::TypeInconnu));
        }
    };
    Ok(d.map(|_| ()))
}

/// Le message traité d'une commande : son accusé, avec son origine.
fn traite(c: &CommandeRecue, accuse: &contrat::Accuse) -> Result<MessageTraite, ErreurCommande> {
    MessageTraite::garder(&c.enveloppe, &c.charge, accuse)
        .map_err(|_| ErreurCommande::SchemaInvalide)
}

/// L'accusé du fait audité `entree`, causé par la commande `commande`.
fn accuse_de(
    commande: MessageId,
    entree: &EntreeAudit,
    doublon: bool,
) -> Result<contrat::Accuse, ErreurCommande> {
    let id = |u: Uuid| {
        contrat::IdUuid::try_from(u.to_string()).map_err(|_| ErreurCommande::ChaineIllisible)
    };
    Ok(contrat::Accuse {
        message_id: id(commande.0)?,
        fait_id: id(entree.enveloppe.message_id().0)?,
        flux_type: contrat::FluxType::DeploiementDemande,
        flux_id: id(entree.enveloppe.agregat_id())?,
        version: std::num::NonZeroU64::new(entree.version().0)
            .ok_or(ErreurCommande::ChaineIllisible)?,
        hash_entree: contrat::Empreinte::try_from(entree.hash_entree.to_string())
            .map_err(|_| ErreurCommande::ChaineIllisible)?,
        doublon,
    })
}

/// L'enveloppe du fait causé par la commande `commande` : même acteur, nature, rôle, jeton et
/// trace ; `cause` = la commande.
///
/// # Errors
/// [`ErreurCommande::SchemaInvalide`] si l'enveloppe ne se construit pas.
pub fn enveloppe_du_fait(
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

#[cfg(test)]
mod tests {
    use super::*;
    use deploiement_domain::Acte;

    // @edge — chaque refus du domaine a un code du contrat ; seules les pannes n'en ont pas.
    #[test]
    fn chaque_refus_du_domaine_a_un_code() {
        use ErreurDomaine as D;
        for e in [
            D::NatureNonAdmise,
            D::ObjetInconnu,
            D::ObjetExistant,
            D::ObjetClos,
            D::NonAutorisee,
            D::CibleDifferente,
            D::MemeDemandeur,
            D::RevisionHorsForme,
        ] {
            assert!(ErreurCommande::Domaine(e).code().is_some(), "{e:?}");
        }
        assert_eq!(ErreurCommande::Magasin.code(), None);
        assert_eq!(ErreurCommande::ChaineIllisible.code(), None);
        // Contrat 0.4.0 : chaque refus propre au déploiement a son code, aucun n'est rabattu sur
        // un code de l'associé (attente-l3b, L3b-3).
        for (e, code) in [
            (D::NatureNonAdmise, contrat::CodeRefus::NatureNonAdmise),
            (D::NonAutorisee, contrat::CodeRefus::NonAutorisee),
            (D::CibleDifferente, contrat::CodeRefus::CibleDifferente),
            (D::MemeDemandeur, contrat::CodeRefus::MemeDemandeur),
            (D::RevisionHorsForme, contrat::CodeRefus::SchemaInvalide),
            (D::ObjetClos, contrat::CodeRefus::ObjetClos),
        ] {
            assert_eq!(ErreurCommande::Domaine(e).code(), Some(code), "{e:?}");
        }
    }

    // @edge — le flux d'une demande est `deploiement.demande`, celui que le contrat nomme.
    #[test]
    fn flux_de_la_demande() {
        let id = Uuid::now_v7();
        assert_eq!(flux(id), StreamId::new("deploiement.demande", id));
        assert_eq!(
            acte_de(contrat::TypeMessage::DeploiementDemander),
            Some(Acte::Demander)
        );
    }
}
