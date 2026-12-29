//! # kongruenz-monolith
//!
//! Binaire de la **première tranche** : le noyau, ses bus, l'OS d'associé et le déploiement
//! consenti (ADR-019, story L.3) et l'OS d'entité (ADR-022, story E1.1) tournent dans un seul processus et partagent un
//! `InMemoryEventBus`. Il ne monte aucun autre module : le gate `verify` (règle V5) refuse qu'il
//! lie un crate du workspace hors noyau, bus, contrat, crates nommés de l'associé, du
//! déploiement et de l'entité, et adaptateurs du noyau (story 0.3, story 2.3, story 4.5b ; story L.3, décision du
//! PO du 2026-12-14).
//!
//! Il sert le contrat HTTP (`associe-http`, `docs/contrat/openapi.yaml`) sur `KZ_ECOUTE`
//! (défaut `127.0.0.1:8080` `[à confirmer]`). Ses adaptateurs se lisent de l'environnement
//! (`config`) :
//! - configuration complète : base de l'OS, OpenBao transit et Keycloak (story 4.5b,
//!   attente-4.5 E-1) ;
//! - aucune configuration : ports absents qui refusent tout, aucun jeton accepté, `/pret` à 503
//!   (développement sans service, attente-associe B-9) ;
//! - configuration partielle ou hors forme : refus de démarrer, les noms seuls (jamais les
//!   valeurs).

use std::process::ExitCode;
use std::sync::Arc;

use associe_application::lecture::SourceTrousseau;
use associe_application::memoire::JournalAuditMemoire;
use associe_application::{Lecture, Politique, Projection, ServiceAssocie};
use associe_http::Assemblage;
use associe_http::absents::{
    HabilitationsAbsentes, JetonsAbsents, NonPret, RevocationsAbsentes, SignataireAbsent,
};
use deploiement_application::{LectureDeploiements, ServiceDeploiement, VueDeploiements};
use entite_application::ServiceEntite;
use kongruenz_event_bus_inmemory::InMemoryEventBus;
use kongruenz_kernel::audit::{CleId, Trousseau};
use kongruenz_kernel::event_bus::EventBus;
use kongruenz_kernel::time::{Clock, SystemClock};
use kongruenz_memoire::MagasinAuditMemoire;

use crate::aiguillage::{PontDeploiement, PontEntite, PontLecture};

mod aiguillage;
mod branchement;
mod config;

/// Ce que le binaire monte, dans l'ordre où il le monte.
const MODULES: [&str; 6] = [
    "noyau",
    "bus",
    associe_application::MODULE,
    deploiement_application::MODULE,
    entite_application::MODULE,
    "http",
];

/// Adresse d'écoute par défaut.
const ECOUTE: &str = "127.0.0.1:8080";

/// Les ports absents : tout est refusé, rien n'est écrit.
fn absents() -> Result<Assemblage, &'static str> {
    let cle = CleId::try_from("absente".to_owned()).map_err(|_| "nom de clé hors forme")?;
    let horloge: Arc<dyn Clock> = Arc::new(SystemClock);
    let journal = Arc::new(JournalAuditMemoire::new());
    let signataire = Arc::new(SignataireAbsent::new(cle));
    let mut service = ServiceAssocie::new(
        journal.clone(),
        Arc::new(HabilitationsAbsentes),
        Arc::new(RevocationsAbsentes),
        signataire.clone(),
        horloge.clone(),
        Politique::default(),
    )
    .map_err(|_| "table des vocabulaires invalide")?;
    // Le déploiement sur les mêmes ports absents : il refuse tout, n'écrit rien.
    let magasin = Arc::new(MagasinAuditMemoire::new());
    let mut deploiement = ServiceDeploiement::new(
        magasin.clone(),
        Arc::new(HabilitationsAbsentes),
        Arc::new(RevocationsAbsentes),
        signataire.clone(),
        horloge.clone(),
        deploiement_application::Politique::default(),
    )
    .map_err(|_| "table des vocabulaires du déploiement invalide")?;
    // L'entité de même.
    let entite = ServiceEntite::new(
        magasin.clone(),
        Arc::new(HabilitationsAbsentes),
        Arc::new(RevocationsAbsentes),
        signataire,
        horloge.clone(),
        entite_application::Politique::default(),
    )
    .map_err(|_| "table des vocabulaires de l'entité invalide")?;
    let trousseau: SourceTrousseau = Arc::new(Trousseau::new);
    // La vue des demandes sur le même magasin vide : toute demande est inconnue.
    let vue = Arc::new(VueDeploiements::new(trousseau.clone()));
    deploiement.abonner(vue.clone());
    let lecture_deploiements =
        LectureDeploiements::new(vue, magasin, trousseau.clone(), horloge.clone());
    let projection = Arc::new(Projection::new(trousseau.clone()));
    service.abonner(projection.clone());
    let lecture = Lecture::new(journal, projection, trousseau, horloge.clone());
    Ok(Assemblage {
        service: Arc::new(service),
        lecture: Arc::new(lecture),
        jetons: Arc::new(JetonsAbsents),
        horloge,
        sonde: Arc::new(NonPret),
        revocations: Arc::new(RevocationsAbsentes),
        modules: vec![
            Arc::new(PontDeploiement::new(Arc::new(deploiement))),
            Arc::new(PontEntite::new(Arc::new(entite))),
        ],
        deploiements: Some(Arc::new(PontLecture::new(Arc::new(lecture_deploiements)))),
    })
}

fn main() -> ExitCode {
    // L'EventBus partagé : un seul InMemoryEventBus pour la tranche.
    let event_bus: Arc<dyn EventBus> = Arc::new(InMemoryEventBus::new());
    drop(event_bus);

    let configuration = match config::lire(|n| std::env::var(n).ok()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("kongruenz: {e}");
            return ExitCode::FAILURE;
        }
    };
    let adresse = std::env::var("KZ_ECOUTE").unwrap_or_else(|_| ECOUTE.to_owned());
    let servi = actix_web::rt::System::new().block_on(async move {
        let assemblage = configuration
            .as_ref()
            .map_or_else(absents, branchement::assembler);
        let assemblage = match assemblage {
            Ok(a) => a,
            Err(nom) => {
                eprintln!("kongruenz: branchement impossible : {nom}");
                return Err(());
            }
        };
        println!("modules montés : {}", MODULES.join(", "));
        println!(
            "adaptateurs : {}",
            if configuration.is_some() {
                "base, OpenBao, Keycloak"
            } else {
                "absents (refus de tout)"
            }
        );
        associe_http::servir_sur(assemblage, &adresse)
            .await
            .map_err(|_| eprintln!("kongruenz: écoute impossible"))
    });
    if servi.is_err() {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "cible de test")]
    use super::*;
    use kongruenz_contrat::TypeMessage as T;

    /// Vrai si un seul module de l'assemblage prend `t`.
    pub fn un_seul_prend(a: &Assemblage, t: T) -> bool {
        a.modules.iter().filter(|m| m.prend(t)).count() == 1
    }

    // @happy — TE-E08 (story E1.1) : sans adaptateurs réels aussi, l'entité est montée sur la route
    // des commandes, à côté du déploiement ; une commande de l'associé ne va à aucun des deux.
    #[test]
    fn l_entite_est_montee_sur_les_ports_absents() {
        let a = absents().unwrap();
        for t in [
            T::EntiteProposerConstitution,
            T::EntiteConsentirConstitution,
            T::DeploiementDemander,
        ] {
            assert!(un_seul_prend(&a, t), "{t:?}");
        }
        assert!(!a.modules.iter().any(|m| m.prend(T::RfcProposer)));
    }
}
