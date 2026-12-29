//! Le déploiement consenti et l'OS d'entité sur la route des commandes (ADR-019, story L.3 ; ADR-022,
//! story E1.1) : le pont du port
//! `ModuleCommandes` de l'adaptateur HTTP vers l'entrée de chacun (`deploiement-http`, `entite-http`) ; et
//! la vue du déploiement (story L.3b) : le pont du port `LectureDeploiement` vers la lecture des demandes.
//! Il recopie l'émetteur vérifié champ à champ : aucun module ne dépend de l'autre (attente-l2,
//! L2-7), seul le binaire les connaît tous.

use std::sync::Arc;

use associe_http::{LectureDeploiement, LectureIndisponible, ModuleCommandes};
use async_trait::async_trait;
use deploiement_application::{ErreurLectureDeploiement, LectureDeploiements, ServiceDeploiement};
use deploiement_http::EntreeDeploiement;
use entite_application::ServiceEntite;
use entite_http::EntreeEntite;
use kongruenz_contrat as contrat;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::enveloppe::TraceId;
use kongruenz_kernel::time::OccurredAt;
use uuid::Uuid;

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

/// L'OS d'entité (story E1.1), vu par l'adaptateur HTTP de la tranche.
#[derive(Debug)]
pub struct PontEntite(EntreeEntite);

impl PontEntite {
    pub const fn new(service: Arc<ServiceEntite>) -> Self {
        Self(EntreeEntite::new(service))
    }
}

#[async_trait]
impl ModuleCommandes for PontEntite {
    fn prend(&self, t: contrat::TypeMessage) -> bool {
        entite_http::prend(t)
    }

    async fn executer(
        &self,
        commande: contrat::Commande,
        e: associe_application::Emetteur,
        maintenant: OccurredAt,
        trace: TraceId,
    ) -> Result<contrat::Accuse, Option<CodeRefus>> {
        let emetteur = entite_application::Emetteur {
            acteur: e.acteur,
            nature: e.nature,
            role: e.role,
            jeton_id: e.jeton_id,
        };
        self.0.executer(commande, emetteur, maintenant, trace).await
    }
}

/// La vue des demandes, vue par l'adaptateur HTTP de la tranche.
#[derive(Debug)]
pub struct PontLecture(Arc<LectureDeploiements>);

impl PontLecture {
    pub const fn new(lecture: Arc<LectureDeploiements>) -> Self {
        Self(lecture)
    }
}

#[async_trait]
impl LectureDeploiement for PontLecture {
    async fn demande(
        &self,
        demande_id: Uuid,
    ) -> Result<Option<contrat::Deploiement>, LectureIndisponible> {
        match self.0.demande(demande_id).await {
            Ok(d) => Ok(Some(d)),
            Err(ErreurLectureDeploiement::Inconnue) => Ok(None),
            Err(ErreurLectureDeploiement::Magasin) => Err(LectureIndisponible),
        }
    }
}
