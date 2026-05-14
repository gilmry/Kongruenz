//! Commands de Koprogo (CQRS write).
//!
//! Squelettes — à étoffer module par module.

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateBuildingCommand {
    pub address: String,
    pub units: Vec<UnitInput>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UnitInput {
    pub label: String,
    pub tantiemes: u32,
}
