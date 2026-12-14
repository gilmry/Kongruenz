//! Le déploiement consenti sur la route des commandes (ADR-019, story L.3) : le pont du port
//! `ModuleCommandes` de l'adaptateur HTTP vers l'entrée du déploiement (`deploiement-http`).
//! Il recopie l'émetteur vérifié champ à champ : aucun module ne dépend de l'autre (attente-l2,
//! L2-7), seul le binaire les connaît tous deux.

use std::sync::Arc;

use associe_http::ModuleCommandes;
use async_trait::async_trait;
use deploiement_application::ServiceDeploiement;
use deploiement_http::EntreeDeploiement;
use kongruenz_contrat as contrat;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::enveloppe::TraceId;
use kongruenz_kernel::time::OccurredAt;

/// Le déploiement, vu par l'adaptateur HTTP de la tranche.
#[derive(Debug)]
pub struct PontDeploiement(EntreeDeploiement);

impl PontDeploiement {
    pub const fn new(service: Arc<ServiceDeploiement>) -> Self {
        Self(EntreeDeploiement::new(service))
    }
}

#[async_trait]
impl ModuleCommandes for PontDeploiement {
    fn prend(&self, t: contrat::TypeMessage) -> bool {
        deploiement_http::prend(t)
    }

    async fn executer(
        &self,
        commande: contrat::Commande,
        e: associe_application::Emetteur,
        maintenant: OccurredAt,
        trace: TraceId,
    ) -> Result<contrat::Accuse, Option<CodeRefus>> {
        let emetteur = deploiement_application::Emetteur {
            acteur: e.acteur,
            nature: e.nature,
            role: e.role,
            jeton_id: e.jeton_id,
        };
        self.0.executer(commande, emetteur, maintenant, trace).await
    }
}
