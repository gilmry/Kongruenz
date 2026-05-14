//! CQRS — chemin **lecture** (Queries).
//!
//! Une [`Query`] retourne un DTO optimisé pour la lecture (un *Read Model*).
//! Le handler peut court-circuiter le domaine et frapper directement un
//! Read Model pré-calculé par un projector. C'est légitime : la lecture
//! n'a pas d'invariant à protéger.

use crate::result::KernelResult;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// Marker d'une `Query`.
pub trait Query: Serialize + for<'de> Deserialize<'de> + Send + Sync + 'static {
    /// Type retourné (DTO) : doit être sérialisable.
    type Output: Serialize + for<'de> Deserialize<'de> + Send + 'static;

    /// Nom canonique (`<module>.<Find|List|Get><Thing>`).
    fn query_type(&self) -> &'static str;
}

/// Handler d'une query spécifique.
#[async_trait]
pub trait QueryHandler<Q: Query>: Send + Sync {
    async fn handle(&self, query: Q) -> KernelResult<Q::Output>;
}

/// Bus de queries.
#[async_trait]
pub trait QueryBus: Send + Sync {
    async fn dispatch<Q: Query>(&self, query: Q) -> KernelResult<Q::Output>;
}
