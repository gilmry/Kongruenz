//! # deploiement-http
//!
//! Entrée du déploiement consenti (ADR-019, story L.3) par la route des commandes du contrat
//! (`POST /v1/commandes`, ADR-013). Rouge : rien n'est encore aiguillé.

use std::sync::Arc;

use deploiement_application::{Emetteur, ServiceDeploiement};
use kongruenz_contrat as contrat;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::enveloppe::TraceId;
use kongruenz_kernel::time::OccurredAt;

/// Vrai si `t` est un type du déploiement.
#[must_use]
pub const fn prend(_t: contrat::TypeMessage) -> bool {
    false
}

/// L'entrée du déploiement : les cas d'usage, vus par la route des commandes.
pub struct EntreeDeploiement {
    service: Arc<ServiceDeploiement>,
}

impl std::fmt::Debug for EntreeDeploiement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EntreeDeploiement").finish_non_exhaustive()
    }
}

impl EntreeDeploiement {
    #[must_use]
    pub const fn new(service: Arc<ServiceDeploiement>) -> Self {
        Self { service }
    }

    /// Traite une commande du déploiement.
    ///
    /// # Errors
    /// Le code de refus du contrat, ou `None` pour une panne.
    pub async fn executer(
        &self,
        _commande: contrat::Commande,
        _emetteur: Emetteur,
        _maintenant: OccurredAt,
        _trace: TraceId,
    ) -> Result<contrat::Accuse, Option<CodeRefus>> {
        let _ = &self.service;
        Err(None)
    }
}
