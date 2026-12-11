//! Repository in-memory pour tests et démos.

use async_trait::async_trait;
use kongruenz_kernel::result::KernelResult;
use koprogo_application::ports::BuildingRepository;
use koprogo_domain::building::{BuildingAggregate, BuildingId};
use std::collections::HashMap;
use tokio::sync::RwLock;

#[derive(Default)]
pub struct InMemoryBuildingRepository {
    store: RwLock<HashMap<BuildingId, BuildingAggregate>>,
}

impl InMemoryBuildingRepository {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl BuildingRepository for InMemoryBuildingRepository {
    async fn find_by_id(&self, id: &BuildingId) -> KernelResult<Option<BuildingAggregate>> {
        Ok(self.store.read().await.get(id).cloned())
    }

    async fn save(&self, building: &BuildingAggregate) -> KernelResult<()> {
        self.store
            .write()
            .await
            .insert(*building.id(), building.clone());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use koprogo_domain::building::{Tantiemes, Unit};

    fn unit(label: &str, t: u32) -> Unit {
        Unit {
            label: label.into(),
            tantiemes: Tantiemes::try_new(t).unwrap(),
        }
    }

    #[tokio::test]
    async fn save_and_find() {
        let repo = InMemoryBuildingRepository::new();
        let id = BuildingId::new();
        let building = BuildingAggregate::new(
            id,
            "rue de la Loi 16, 1000 Bruxelles",
            vec![unit("A1", 5000), unit("A2", 5000)],
        )
        .unwrap();

        repo.save(&building).await.unwrap();
        let loaded = repo.find_by_id(&id).await.unwrap();
        assert!(loaded.is_some());
        assert_eq!(
            loaded.unwrap().address(),
            "rue de la Loi 16, 1000 Bruxelles"
        );
    }
}
