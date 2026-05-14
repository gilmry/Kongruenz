//! Ports (traits) que l'infrastructure implémente.

use async_trait::async_trait;
use kongruenz_kernel::result::KernelResult;
use koprogo_domain::building::{BuildingAggregate, BuildingId};

/// Port de persistance d'un `BuildingAggregate`.
///
/// Implémentations attendues : `PostgresBuildingRepository` (serveur),
/// `SqliteBuildingRepository` (Tauri embarqué), `InMemoryBuildingRepository`
/// (tests).
#[async_trait]
pub trait BuildingRepository: Send + Sync {
    async fn find_by_id(&self, id: &BuildingId) -> KernelResult<Option<BuildingAggregate>>;
    async fn save(&self, building: &BuildingAggregate) -> KernelResult<()>;
}
