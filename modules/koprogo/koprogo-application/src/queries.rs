//! Queries de Koprogo (CQRS read).
//!
//! Squelettes — à étoffer module par module.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct FindBuildingByIdQuery {
    pub building_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BuildingDto {
    pub id: Uuid,
    pub address: String,
    pub unit_count: u32,
}
