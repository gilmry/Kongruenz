//! Les cas d'usage du rôle d'associé : un traitement par commande (architecture § 2).
//!
//! Ordre : forme (type connu, vocabulaire, charge du type) ; habilitation relue par `jti`,
//! revérifiée, puis confrontée aux révocations (ADR-012 amendé, story 1.10, A-14 option A) ; idempotence par `message_id` (le même message rend le même accusé) ;
//! repli de l'agrégat, décision du domaine ; enveloppe du fait (`cause` = la commande) ; scellé
//! (haché et signé, ADR-011) ; ajout au journal avec le marquage de la commande ; publication aux
//! abonnés, seulement après l'ajout.

use std::sync::Arc;

use associe_domain::{Citation, Conflit, Decision, ErreurDomaine, Proposition};
use kongruenz_contrat as contrat;
use kongruenz_contrat::vocabulaires::{ErreurTableTranche, VERSION_COURANTE, table_vocabulaires};
use kongruenz_kernel::audit::{EntreeAudit, ErreurAudit, Signataire, sceller};
use kongruenz_kernel::enveloppe::{Enveloppe, MessageId};
use kongruenz_kernel::event_store::{StreamId, Version};
use kongruenz_kernel::faits::MessageTraite;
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

use crate::commande::{CommandeRecue, uuid};
use crate::ports::{AbonneFaits, Accuse, ErreurJournal, JournalAudit};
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
    #[error("journal indisponible")]
    Journal,
    #[error("chaîne d'audit illisible")]
    ChaineIllisible,
}

impl ErreurCommande {
    /// Le code de refus du contrat ; `None` pour une panne technique, qui n'est pas un refus
    /// `[à confirmer, attente-associe B-6]`.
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
            Self::Vocabulaire(ErreurVocabulaire::ChargeIncompatible) | Self::SchemaInvalide => {
                Some(C::SchemaInvalide)
            }
            Self::Domaine(ErreurDomaine::ActeurNonHumain) => Some(C::ActeurNonHumain),
            Self::Domaine(ErreurDomaine::ObjetInconnu) => Some(C::ObjetInconnu),
            Self::Domaine(ErreurDomaine::ObjetClos) => Some(C::ObjetClos),
            Self::Domaine(ErreurDomaine::ConflitNonEscalade) => Some(C::ConflitNonEscalade),
            Self::Domaine(ErreurDomaine::ObjetExistant) | Self::ConflitDeVersion => {
                Some(C::ConflitDeVersion)
            }
            Self::SignataireIndisponible => Some(C::SignataireIndisponible),
            Self::Journal | Self::ChaineIllisible => None,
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

impl From<ErreurJournal> for ErreurCommande {
    fn from(e: ErreurJournal) -> Self {
        match e {
            ErreurJournal::ConflitDeVersion => Self::ConflitDeVersion,
            ErreurJournal::DejaTraite | ErreurJournal::Indisponible => Self::Journal,
        }
    }
}

/// Niveau exigé et plafonds appliqués. Valeurs de la tranche `[hypothèse à valider : niveaux du
/// royaume, attente-noyau A-6]`.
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

/// La portée qu'exige un type de commande `[hypothèse à valider : noms des portées du royaume,
/// attente-associe B-5]`.
///
/// Le déploiement (ADR-019) n'est pas un acte de l'associé : aucune portée
/// ici ; ses portées viennent avec son cas d'usage (story L.2, attente-l1 L1-5). De même pour l'OS
/// d'entité (ADR-022).
#[must_use]
pub const fn portee_exigee(t: contrat::TypeMessage) -> Option<&'static str> {
    use contrat::TypeMessage as T;
    match t {
        T::RfcProposer => Some("associe.rfc.proposer"),
        T::RfcConsentir => Some("associe.rfc.consentir"),
        T::RfcObjecter => Some("associe.rfc.objecter"),
        T::ConflitSignaler => Some("associe.conflit.signaler"),
        T::ConflitDeciderEscalade => Some("associe.conflit.decider_escalade"),
        T::RfcProposee
        | T::RfcConsentementDonne
        | T::RfcObjectionLevee
        | T::ConflitSignale
        | T::ConflitEscaladeDecidee
        | T::DeploiementDemander
        | T::DeploiementAutoriser
        | T::DeploiementConstaterApplication
        | T::DeploiementConstaterEchec
        | T::DeploiementDemandee
        | T::DeploiementAutorisee
        | T::DeploiementAppliquee
        | T::DeploiementEchouee
        | T::EntiteProposerConstitution
        | T::EntiteConsentirConstitution
        | T::EntiteAdmettreMembre
        | T::EntiteRetirerMembre
        | T::EntiteOuvrirMandat
        | T::EntiteCloreMandat
        | T::EntiteReecrireForme
        | T::EntiteDurcirPlafond
        | T::EntiteProposerDecision
        | T::EntiteVoter
        | T::EntiteConstaterResultat
        | T::EntiteConstitutionProposee
        | T::EntiteConstitutionConsentie
        | T::EntiteMembreAdmis
        | T::EntiteMembreRetire
        | T::EntiteMandatOuvert
        | T::EntiteMandatClos
        | T::EntiteFormeReecrite
        | T::EntitePlafondDurci
        | T::EntiteDecisionProposee
        | T::EntiteVoixExprimee
        | T::EntiteResultatConstate => None,
    }
}

/// Le type du fait que produit une commande.
#[must_use]
pub const fn fait_de(t: contrat::TypeMessage) -> Option<contrat::TypeMessage> {
    use contrat::TypeMessage as T;
    match t {
        T::RfcProposer => Some(T::RfcProposee),
        T::RfcConsentir => Some(T::RfcConsentementDonne),
        T::RfcObjecter => Some(T::RfcObjectionLevee),
        T::ConflitSignaler => Some(T::ConflitSignale),
        T::ConflitDeciderEscalade => Some(T::ConflitEscaladeDecidee),
        T::RfcProposee
        | T::RfcConsentementDonne
        | T::RfcObjectionLevee
        | T::ConflitSignale
        | T::ConflitEscaladeDecidee
        | T::DeploiementDemander
        | T::DeploiementAutoriser
        | T::DeploiementConstaterApplication
        | T::DeploiementConstaterEchec
        | T::DeploiementDemandee
        | T::DeploiementAutorisee
        | T::DeploiementAppliquee
        | T::DeploiementEchouee
        | T::EntiteProposerConstitution
        | T::EntiteConsentirConstitution
        | T::EntiteAdmettreMembre
        | T::EntiteRetirerMembre
        | T::EntiteOuvrirMandat
        | T::EntiteCloreMandat
        | T::EntiteReecrireForme
        | T::EntiteDurcirPlafond
        | T::EntiteProposerDecision
        | T::EntiteVoter
        | T::EntiteConstaterResultat
        | T::EntiteConstitutionProposee
        | T::EntiteConstitutionConsentie
        | T::EntiteMembreAdmis
        | T::EntiteMembreRetire
        | T::EntiteMandatOuvert
        | T::EntiteMandatClos
        | T::EntiteFormeReecrite
        | T::EntitePlafondDurci
        | T::EntiteDecisionProposee
        | T::EntiteVoixExprimee
        | T::EntiteResultatConstate => None,
    }
}

/// Le flux d'un objet du rôle d'associé.
#[must_use]
pub fn flux(agregat: &str, id: Uuid) -> StreamId {
    StreamId::new(format!("associe.{agregat}"), id)
}

/// Les cas d'usage du rôle d'associé.
pub struct ServiceAssocie {
    journal: Arc<dyn JournalAudit>,
    habilitations: Arc<dyn Habilitations>,
    revocations: Arc<dyn Revocations>,
    signataire: Arc<dyn Signataire>,
    horloge: Arc<dyn Clock>,
    politique: Politique,
    table: TableVocabulaires,
    abonnes: Vec<Arc<dyn AbonneFaits>>,
}

impl std::fmt::Debug for ServiceAssocie {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ServiceAssocie")
            .field("politique", &self.politique)
            .finish_non_exhaustive()
    }
}

impl ServiceAssocie {
    /// Assemble les cas d'usage sur leurs ports. `revocations` est le registre où l'adaptateur
    /// de déconnexion inscrit les sessions fermées (`POST /v1/revocations`) : le même, pour
    /// qu'une déconnexion reçue compte à la commande suivante (A-14, option A).
    ///
    /// # Errors
    /// Si la table des dix types ne se construit pas (impossible par construction ; testé au
    /// contrat).
    pub fn new(
        journal: Arc<dyn JournalAudit>,
        habilitations: Arc<dyn Habilitations>,
        revocations: Arc<dyn Revocations>,
        signataire: Arc<dyn Signataire>,
        horloge: Arc<dyn Clock>,
        politique: Politique,
    ) -> Result<Self, ErreurTableTranche> {
        Ok(Self {
            journal,
            habilitations,
            revocations,
            signataire,
            horloge,
            politique,
            table: table_vocabulaires()?,
            abonnes: Vec::new(),
        })
    }

    /// Abonne `abonne` aux faits audités : il les reçoit après leur ajout au journal.
    pub fn abonner(&mut self, abonne: Arc<dyn AbonneFaits>) {
        self.abonnes.push(abonne);
    }

    /// Traite une commande et rend son accusé.
    ///
    /// # Errors
    /// Un refus typé ([`ErreurCommande::code`]) ou une panne technique.
    pub async fn executer(&self, c: CommandeRecue) -> Result<Accuse, ErreurCommande> {
        let env = &c.enveloppe;
        // Forme : type connu, vocabulaire juste, charge du type, et c'est une commande.
        self.table.verifier_message(env, &c.charge)?;
        if !env.vocabulaire().est_commande() {
            return Err(ErreurCommande::PasUneCommande);
        }
        let type_commande = contrat::TypeMessage::depuis_noyau(env.type_message())
            .ok_or(ErreurCommande::Vocabulaire(ErreurVocabulaire::TypeInconnu))?;
        let (Some(portee), Some(type_fait)) =
            (portee_exigee(type_commande), fait_de(type_commande))
        else {
            return Err(ErreurCommande::PasUneCommande);
        };
        // Droits : relus par `jti`, revérifiés au traitement, puis confrontés aux révocations
        // (une session fermée est refusée `jeton_revoque` ; un registre en panne n'est pas un
        // accord).
        let maintenant = self.horloge.now();
        let exigence = Exigence {
            portee: Portee::try_from(portee).map_err(|_| ErreurCommande::SchemaInvalide)?,
            niveau_requis: self.politique.niveau_requis,
            personne_seulement: true,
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
        let objet = uuid(crate::commande::objet_vise(&c.charge))?;
        if objet != env.agregat_id() {
            return Err(ErreurCommande::SchemaInvalide);
        }
        let (entrees, decision) = self.decider(&c, objet).await?;
        self.conclure(&c, &entrees, decision.map(|()| type_fait), maintenant)
            .await
    }

    /// Repli de l'agrégat visé et décision du domaine.
    async fn decider(
        &self,
        c: &CommandeRecue,
        objet: Uuid,
    ) -> Result<(Vec<EntreeAudit>, Decision<()>), ErreurCommande> {
        let env = &c.enveloppe;
        let nature = env.nature_acteur();
        let associe = env.acteur();
        match &c.charge {
            contrat::Charge::Proposer(ch) => {
                let entrees = self.journal.charger(&flux("rfc", objet)).await?;
                let p = repli::proposition(&entrees)?;
                let cite = match &ch.conflit_escalade {
                    Some(id) => Some(repli::conflit(
                        &self.journal.charger(&flux("conflit", uuid(id)?)).await?,
                    )?),
                    None => None,
                };
                let citation = cite
                    .as_ref()
                    .map_or(Citation::Aucune, |c| Citation::Conflit(c.as_ref()));
                Proposition::proposer(p.as_ref(), nature, citation)?;
                Ok((entrees, Decision::Fait(())))
            }
            contrat::Charge::Consentir(_) => {
                let entrees = self.journal.charger(&flux("rfc", objet)).await?;
                let p = repli::proposition(&entrees)?;
                let d = Proposition::consentir(p.as_ref(), associe, nature)?;
                Ok((entrees, d.map(|_| ())))
            }
            contrat::Charge::Objecter(o) => {
                let entrees = self.journal.charger(&flux("rfc", objet)).await?;
                let p = repli::proposition(&entrees)?;
                let d = Proposition::objecter(p.as_ref(), associe, nature, repli::motif(o.motif))?;
                Ok((entrees, d.map(|_| ())))
            }
            contrat::Charge::Signaler(_) => {
                let entrees = self.journal.charger(&flux("conflit", objet)).await?;
                let c = repli::conflit(&entrees)?;
                Conflit::signaler(c.as_ref(), nature)?;
                Ok((entrees, Decision::Fait(())))
            }
            contrat::Charge::DeciderEscalade(_) => {
                let entrees = self.journal.charger(&flux("conflit", objet)).await?;
                let c = repli::conflit(&entrees)?;
                Conflit::decider_escalade(c.as_ref(), nature)?;
                Ok((entrees, Decision::Fait(())))
            }
            // Ni le déploiement ni l'entité ne sont des actes de l'associé : sa table le refuse avant d'arriver
            // ici ; refus typé si elle venait à l'accepter (story L.2).
            contrat::Charge::Demander(_)
            | contrat::Charge::Autoriser(_)
            | contrat::Charge::ConstaterApplication(_)
            | contrat::Charge::ConstaterEchec(_)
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
                Err(ErreurCommande::Vocabulaire(ErreurVocabulaire::TypeInconnu))
            }
        }
    }

    /// Scelle et ajoute le fait décidé, ou renvoie l'accusé du fait qui tient déjà l'acte.
    async fn conclure(
        &self,
        c: &CommandeRecue,
        entrees: &[EntreeAudit],
        decision: Decision<contrat::TypeMessage>,
        maintenant: OccurredAt,
    ) -> Result<Accuse, ErreurCommande> {
        let commande = c.enveloppe.message_id();
        match decision {
            Decision::SansEffet { version } => {
                let tenu = entrees
                    .iter()
                    .find(|e| e.version() == version)
                    .ok_or(ErreurCommande::ChaineIllisible)?;
                let accuse = Accuse::de(commande, tenu, false);
                match self.journal.marquer(traite(c, &accuse)?).await {
                    Ok(()) => Ok(Accuse {
                        doublon: true,
                        ..accuse
                    }),
                    Err(ErreurJournal::DejaTraite) => self.deja_traite_ou_panne(c).await,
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
                let accuse = Accuse::de(commande, &entree, false);
                match self
                    .journal
                    .ajouter(entree.clone(), traite(c, &accuse)?)
                    .await
                {
                    Ok(sequence) => {
                        // Publication après l'ajout : un abonné ne voit jamais un fait non audité.
                        for a in &self.abonnes {
                            a.recevoir(sequence, &entree).await;
                        }
                        Ok(accuse)
                    }
                    Err(ErreurJournal::DejaTraite) => self.deja_traite_ou_panne(c).await,
                    Err(e) => Err(e.into()),
                }
            }
        }
    }

    /// L'accusé d'une commande déjà traitée, marqué doublon ; un conflit si le message est celui d'une
    /// autre personne ou d'une autre demande, ou si son origine ne se lit pas (SEC-011).
    async fn deja_traite(&self, c: &CommandeRecue) -> Result<Option<Accuse>, ErreurCommande> {
        self.journal
            .deja_traite(c.enveloppe.message_id())
            .await?
            .map(|octets| {
                reconnaitre::<_, contrat::Accuse>(&octets, &c.enveloppe, &c.charge)
                    .and_then(|a| Accuse::du_contrat(&a))
                    .map(|a| Accuse { doublon: true, ..a })
                    .ok_or(ErreurCommande::ConflitDeVersion)
            })
            .transpose()
    }

    /// L'accusé d'une commande traitée par une écriture concurrente du même message.
    async fn deja_traite_ou_panne(&self, c: &CommandeRecue) -> Result<Accuse, ErreurCommande> {
        self.deja_traite(c).await?.ok_or(ErreurCommande::Journal)
    }

    /// L'état replié d'un conflit.
    ///
    /// # Errors
    /// Journal indisponible ; chaîne illisible.
    pub async fn conflit(&self, id: Uuid) -> Result<Option<Conflit>, ErreurCommande> {
        repli::conflit(&self.journal.charger(&flux("conflit", id)).await?)
    }

    /// L'état replié d'une proposition (lecture, pour les tests et la vue).
    ///
    /// # Errors
    /// Journal indisponible ; chaîne illisible.
    pub async fn proposition(&self, id: Uuid) -> Result<Option<Proposition>, ErreurCommande> {
        repli::proposition(&self.journal.charger(&flux("rfc", id)).await?)
    }
}

/// Le message traité d'une commande : son accusé, avec son origine.
fn traite(c: &CommandeRecue, accuse: &Accuse) -> Result<MessageTraite, ErreurCommande> {
    let accuse = accuse
        .vers_contrat()
        .ok_or(ErreurCommande::ChaineIllisible)?;
    MessageTraite::garder(&c.enveloppe, &c.charge, &accuse)
        .map_err(|_| ErreurCommande::SchemaInvalide)
}

/// L'enveloppe du fait causé par la commande `commande` : même acteur, rôle, jeton et trace ;
/// `cause` = la commande.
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
