//! Une commande reçue : l'enveloppe construite à l'entrée et la charge fermée du contrat.
//!
//! Même construction que les autres OS, recopiée pour ne pas les lier (gate `verify`, V7) : l'adaptateur
//! d'entrée vérifie le jeton et dépose l'habilitation sous son `jti` (ADR-012) ; seul le `jti` entre
//! dans l'enveloppe.

use kongruenz_contrat as contrat;
use kongruenz_kernel::enveloppe::{ActeurId, Enveloppe, JetonId, NatureActeur, Role, TraceId};
use kongruenz_kernel::time::OccurredAt;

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

impl CommandeRecue {
    /// Construit l'enveloppe d'une commande de l'entité.
    ///
    /// # Errors
    /// Type ou charge d'un autre module, type qui n'est pas une commande, identifiant illisible.
    pub fn depuis_contrat(
        _c: contrat::Commande,
        _emetteur: Emetteur,
        _maintenant: OccurredAt,
        _trace_par_defaut: TraceId,
    ) -> Result<Self, ErreurCommande> {
        Err(ErreurCommande::PasEncoreEcrit)
    }
}
