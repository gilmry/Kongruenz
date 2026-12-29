//! Une commande reçue : l'enveloppe construite à l'entrée et la charge fermée du contrat.
//!
//! Même construction que les autres OS, recopiée pour ne pas les lier (gate `verify`, V7) : l'adaptateur
//! d'entrée vérifie le jeton et dépose l'habilitation sous son `jti` (ADR-012) ; seul le `jti` entre
//! dans l'enveloppe.

use kongruenz_contrat as contrat;
use kongruenz_kernel::enveloppe::{
    ActeurId, Enveloppe, JetonId, MessageId, NatureActeur, Role, TraceId, Vocabulaire,
};
use kongruenz_kernel::event_store::Version;
use kongruenz_kernel::time::OccurredAt;
use kongruenz_kernel::vocabulaire::ErreurVocabulaire;
use uuid::Uuid;

use crate::ErreurCommande;
use crate::portees::acte_de;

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

/// L'entité que vise une charge servie ; `None` pour toute autre charge.
#[must_use]
pub const fn entite_visee(charge: &contrat::Charge) -> Option<&contrat::IdUuid> {
    match charge {
        contrat::Charge::ProposerConstitution(c) => Some(&c.entite_id),
        contrat::Charge::ConsentirConstitution(c) => Some(&c.entite_id),
        contrat::Charge::ProposerDecision(c) => Some(&c.entite_id),
        contrat::Charge::Voter(c) => Some(&c.entite_id),
        contrat::Charge::ConstaterResultat(c) => Some(&c.entite_id),
        _ => None,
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
    /// Construit l'enveloppe d'une commande de l'entité. `agregat_version` d'une commande vaut 0 : le
    /// fait qui en résulte fixe la version. La trace reçue est gardée ; sans trace,
    /// `trace_par_defaut` est prise.
    ///
    /// # Errors
    /// Type qui n'est pas une commande, ou que l'entité ne sert pas ; charge d'une autre commande ;
    /// identifiant illisible.
    pub fn depuis_contrat(
        c: contrat::Commande,
        emetteur: Emetteur,
        maintenant: OccurredAt,
        trace_par_defaut: TraceId,
    ) -> Result<Self, ErreurCommande> {
        let vocabulaire: Vocabulaire = c.type_message.vocabulaire().into();
        if !vocabulaire.est_commande() {
            return Err(ErreurCommande::PasUneCommande);
        }
        if acte_de(c.type_message).is_none() {
            return Err(ErreurVocabulaire::TypeInconnu.into());
        }
        let trace = match &c.trace_id {
            Some(t) => TraceId::try_from(t.as_str()).map_err(|_| ErreurCommande::SchemaInvalide)?,
            None => trace_par_defaut,
        };
        let entite = entite_visee(&c.charge).ok_or(ErreurCommande::SchemaInvalide)?;
        let mut constructeur = Enveloppe::constructeur()
            .message_id(MessageId(uuid(&c.message_id)?))
            .type_message(
                c.type_message
                    .vers_noyau(c.version)
                    .map_err(|_| ErreurCommande::SchemaInvalide)?,
            )
            .vocabulaire(vocabulaire)
            .survenu_le(maintenant)
            .agregat_id(uuid(entite)?)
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
