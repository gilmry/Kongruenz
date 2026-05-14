//! Trait `Repository` générique.
//!
//! Convention Maury : un port `Repository<Aggregate, Id>` vit dans
//! `<module>-application/ports/`. L'adapter d'infrastructure (Postgres,
//! SQLite, in-memory) l'implémente dans `<module>-infrastructure/`.

use crate::result::KernelResult;
use async_trait::async_trait;

/// Repository d'un agrégat `A` identifié par `Id`.
///
/// Le trait est volontairement **minimal**. Chaque module peut étendre
/// avec ses propres méthodes spécifiques (`find_by_owner`, `list_active`…)
/// via un trait dédié dans son `application/ports/`.
#[async_trait]
pub trait Repository<A, Id>: Send + Sync
where
    A: Send + Sync + 'static,
    Id: Send + Sync + 'static,
{
    /// Charge un agrégat par identifiant. `Ok(None)` si absent.
    async fn load(&self, id: &Id) -> KernelResult<Option<A>>;

    /// Persiste un agrégat (insert ou update).
    async fn save(&self, aggregate: &A) -> KernelResult<()>;

    /// Supprime un agrégat.
    async fn delete(&self, id: &Id) -> KernelResult<()>;
}
