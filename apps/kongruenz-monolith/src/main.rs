//! # kongruenz-monolith
//!
//! Assemblage **monolithe** de l'écosystème Kongruenz : tous les modules
//! tournent dans un seul processus, partagent un `InMemoryEventBus`.
//!
//! Pour passer en microservices, on remplace `InMemoryEventBus` par
//! `MessageBrokerEventBus` et on déploie chaque module dans son propre
//! binaire (voir `apps/koprogo-microservice/` à venir).

use kongruenz_event_bus_inmemory::InMemoryEventBus;
use kongruenz_kernel::event_bus::EventBus;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Kongruenz — assemblage monolithe (squelette)");
    println!("Modules : koprogo, banko, gestudio, taginy, digital-flows");

    // L'EventBus partagé : un seul InMemoryEventBus pour tout l'écosystème.
    let event_bus: Arc<dyn EventBus> = Arc::new(InMemoryEventBus::new());

    // À venir :
    // - configuration HTTP (Actix) ;
    // - configuration Tauri ;
    // - enregistrement des subscribers de chaque module ;
    // - bootstrap des migrations Postgres ;
    // - mise en route des projectors (read models).

    let _ = event_bus;
    Ok(())
}
