//! # kongruenz-monolith
//!
//! Binaire de la **première tranche** : le noyau, ses bus et l'OS d'associé tournent dans un
//! seul processus et partagent un `InMemoryEventBus`. Il ne monte rien d'autre : le gate
//! `verify` (règle V5) refuse qu'il lie un crate du workspace hors noyau, bus, contrat et
//! des trois crates de l'associé (story 0.3, story 2.3).
//!
//! Il sert le contrat HTTP (`associe-http`, `docs/contrat/openapi.yaml`) sur `KZ_ECOUTE`
//! (défaut `127.0.0.1:8080` `[à confirmer]`). Tant que la vérification des jetons (lot 4), le
//! signataire et les habilitations réels ne sont pas livrés, il branche des ports absents qui
//! refusent tout : aucun jeton accepté, `/pret` à 503 (attente-associe B-9).

use std::process::ExitCode;
use std::sync::Arc;

use associe_application::lecture::SourceTrousseau;
use associe_application::memoire::JournalAuditMemoire;
use associe_application::{Lecture, Politique, Projection, ServiceAssocie};
use associe_http::Assemblage;
use associe_http::absents::{
    HabilitationsAbsentes, JetonsAbsents, NonPret, RevocationsAbsentes, SignataireAbsent,
};
use kongruenz_event_bus_inmemory::InMemoryEventBus;
use kongruenz_kernel::audit::{CleId, Trousseau};
use kongruenz_kernel::event_bus::EventBus;
use kongruenz_kernel::time::{Clock, SystemClock};

/// Ce que le binaire monte, dans l'ordre où il le monte.
const MODULES: [&str; 4] = ["noyau", "bus", associe_application::MODULE, "http"];

/// Adresse d'écoute par défaut.
const ECOUTE: &str = "127.0.0.1:8080";

fn main() -> ExitCode {
    // L'EventBus partagé : un seul InMemoryEventBus pour la tranche.
    let event_bus: Arc<dyn EventBus> = Arc::new(InMemoryEventBus::new());
    drop(event_bus);

    let Ok(cle) = CleId::try_from("absente".to_owned()) else {
        eprintln!("kongruenz: nom de clé hors forme");
        return ExitCode::FAILURE;
    };
    let horloge: Arc<dyn Clock> = Arc::new(SystemClock);
    let journal = Arc::new(JournalAuditMemoire::new());
    let Ok(mut service) = ServiceAssocie::new(
        journal.clone(),
        Arc::new(HabilitationsAbsentes),
        Arc::new(SignataireAbsent::new(cle)),
        horloge.clone(),
        Politique::default(),
    ) else {
        eprintln!("kongruenz: table des vocabulaires invalide");
        return ExitCode::FAILURE;
    };
    let trousseau: SourceTrousseau = Arc::new(Trousseau::new);
    let projection = Arc::new(Projection::new(trousseau.clone()));
    service.abonner(projection.clone());
    let lecture = Lecture::new(journal, projection, trousseau, horloge.clone());
    let assemblage = Assemblage {
        service: Arc::new(service),
        lecture: Arc::new(lecture),
        jetons: Arc::new(JetonsAbsents),
        horloge,
        sonde: Arc::new(NonPret),
        revocations: Arc::new(RevocationsAbsentes),
    };

    let adresse = std::env::var("KZ_ECOUTE").unwrap_or_else(|_| ECOUTE.to_owned());
    println!("modules montés : {}", MODULES.join(", "));
    if associe_http::servir(assemblage, &adresse).is_err() {
        eprintln!("kongruenz: écoute impossible");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
