//! Une commande reçue : l'enveloppe construite à l'entrée et la charge fermée du contrat.
//!
//! Même construction que l'OS d'associé (`associe-application`, module `commande`), recopiée pour
//! ne pas lier un module à l'autre (attente-l2, L2-7) : l'adaptateur d'entrée vérifie le jeton,
//! dépose l'habilitation sous son `jti` (ADR-012), puis construit la commande par
//! [`CommandeRecue::depuis_contrat`]. Seul le `jti` entre dans l'enveloppe.

use kongruenz_contrat as contrat;
use kongruenz_kernel::enveloppe::{
    ActeurId, Enveloppe, JetonId, MessageId, NatureActeur, Role, TraceId,
};
use kongruenz_kernel::event_store::Version;
use kongruenz_kernel::time::OccurredAt;
use uuid::Uuid;

use crate::ErreurCommande;

/// Qui émet la commande, tel que l'a établi la vérification du jeton.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Emetteur {
    pub acteur: ActeurId,
    pub nature: NatureActeur,
    pub role: Role,
    pub jeton_id: JetonId,
}

/// Une commande prête à traiter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandeRecue {
    pub enveloppe: Enveloppe,
    pub charge: contrat::Charge,
}

/// La demande que vise une charge du déploiement ; `None` pour une charge d'un autre module.
#[must_use]
pub const fn demande_visee(charge: &contrat::Charge) -> Option<&contrat::IdUuid> {
    match charge {
        contrat::Charge::Demander(c) => Some(&c.demande_id),
        contrat::Charge::Autoriser(c) => Some(&c.demande_id),
        contrat::Charge::ConstaterApplication(c) => Some(&c.demande_id),
        contrat::Charge::ConstaterEchec(c) => Some(&c.demande_id),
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
        | contrat::Charge::ConstaterResultat(_) => None,
    }
}

/// Un UUID du contrat, relu.
///
/// # Errors
/// [`ErreurCommande::SchemaInvalide`] si le texte n'est pas un UUID.
pub fn uuid(id: &contrat::IdUuid) -> Result<Uuid, ErreurCommande> {
    Uuid::parse_str(id.as_str()).map_err(|_| ErreurCommande::SchemaInvalide)
}

impl CommandeRecue {
    /// Construit l'enveloppe d'une commande du déploiement. `agregat_version` d'une commande vaut
    /// 0 : le fait qui en résulte fixe la version. La trace reçue est gardée ; sans trace,
    /// `trace_par_defaut` est prise.
    ///
    /// # Errors
    /// [`ErreurCommande::SchemaInvalide`] (identifiant illisible, charge d'un autre module),
    /// [`ErreurCommande::PasUneCommande`] (type d'un vocabulaire d'événements).
    pub fn depuis_contrat(
        c: contrat::Commande,
        emetteur: Emetteur,
        maintenant: OccurredAt,
        trace_par_defaut: TraceId,
    ) -> Result<Self, ErreurCommande> {
        let vocabulaire: kongruenz_kernel::enveloppe::Vocabulaire =
            c.type_message.vocabulaire().into();
        if !vocabulaire.est_commande() {
            return Err(ErreurCommande::PasUneCommande);
        }
        let trace = match &c.trace_id {
            Some(t) => TraceId::try_from(t.as_str()).map_err(|_| ErreurCommande::SchemaInvalide)?,
            None => trace_par_defaut,
        };
        let demande = demande_visee(&c.charge).ok_or(ErreurCommande::SchemaInvalide)?;
        let mut constructeur = Enveloppe::constructeur()
            .message_id(MessageId(uuid(&c.message_id)?))
            .type_message(
                c.type_message
                    .vers_noyau(c.version)
                    .map_err(|_| ErreurCommande::SchemaInvalide)?,
            )
            .vocabulaire(vocabulaire)
            .survenu_le(maintenant)
            .agregat_id(uuid(demande)?)
            .agregat_version(Version::INITIAL)
            .acteur(emetteur.acteur)
            .nature_acteur(emetteur.nature)
            .role(emetteur.role)
            .jeton_id(emetteur.jeton_id)
            .trace_id(trace);
        if let Some(cause) = &c.cause {
            constructeur = constructeur.cause(MessageId(uuid(cause)?));
        }
        let enveloppe = constructeur
            .construire()
            .map_err(|_| ErreurCommande::SchemaInvalide)?;
        Ok(Self {
            enveloppe,
            charge: c.charge,
        })
    }
}
