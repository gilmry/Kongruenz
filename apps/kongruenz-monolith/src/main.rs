//! # kongruenz-monolith
//!
//! Binaire de la **première tranche** : le noyau, ses bus et l'OS d'associé tournent dans un
//! seul processus et partagent un `InMemoryEventBus`. Il ne monte rien d'autre : le gate
//! `verify` (règle V5) refuse qu'il lie un crate du workspace hors noyau, bus, contrat et
//! `associe-*` (story 0.3). Les modules d'exemple ont été retirés (story 0.1b) : une
//! fonctionnalité Cargo pour les écarter n'a plus d'objet.
//!
//! Le point d'entrée HTTP (actix-web, contrat `docs/contrat/openapi.yaml`) arrive à la story 2.3.

use kongruenz_event_bus_inmemory::InMemoryEventBus;
use kongruenz_kernel::event_bus::EventBus;
use std::sync::Arc;

/// Ce que le binaire monte, dans l'ordre où il le monte.
const MODULES: [&str; 3] = ["noyau", "bus", associe_application::MODULE];

#[tokio::main]
async fn main() {
    // L'EventBus partagé : un seul InMemoryEventBus pour la tranche.
    let event_bus: Arc<dyn EventBus> = Arc::new(InMemoryEventBus::new());
    drop(event_bus);
    println!("modules montés : {}", MODULES.join(", "));
}
