//! Domain Events de Koprogo.
//!
//! Convention de nommage : `<module>.<aggregate>.<EventName>`.
//! Sérialisés en JSON via `serde` — format pivot polyglotte pour
//! l'interop monolithe ↔ microservices.

use crate::building::BuildingId;
use kongruenz_kernel::event_bus::DomainEvent;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum KoprogoEvent {
    #[serde(rename = "koprogo.building.BuildingCreated")]
    BuildingCreated {
        building_id: BuildingId,
        address: String,
        unit_count: u32,
    },
}

impl DomainEvent for KoprogoEvent {
    fn event_type(&self) -> &'static str {
        match self {
            Self::BuildingCreated { .. } => "koprogo.building.BuildingCreated",
        }
    }
}
