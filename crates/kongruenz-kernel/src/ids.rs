//! Identifiants typés.
//!
//! `AggregateId<A>` est paramétré par un marker pour distinguer les ids
//! au niveau du type (impossible de passer un `BuildingId` à une fonction
//! attendant un `OwnerId`). UUID v7 pour l'**ordonnancement temporel**
//! des événements.

use core::fmt;
use core::marker::PhantomData;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Identifiant de tenant (multi-tenancy : copropriété, banque, école…).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TenantId(pub Uuid);

impl TenantId {
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    #[must_use]
    pub const fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }
}

impl Default for TenantId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for TenantId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Identifiant d'agrégat, typé par un marker `A`.
///
/// ```ignore
/// pub struct Building;
/// pub type BuildingId = AggregateId<Building>;
/// ```
#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub struct AggregateId<A: ?Sized> {
    inner: Uuid,
    #[serde(skip)]
    _marker: PhantomData<fn() -> A>,
}

impl<A: ?Sized> AggregateId<A> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: Uuid::now_v7(),
            _marker: PhantomData,
        }
    }

    #[must_use]
    pub const fn from_uuid(id: Uuid) -> Self {
        Self {
            inner: id,
            _marker: PhantomData,
        }
    }

    #[must_use]
    pub const fn as_uuid(&self) -> &Uuid {
        &self.inner
    }
}

// Implémentations dérivées manuellement à cause de PhantomData.
impl<A: ?Sized> Clone for AggregateId<A> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<A: ?Sized> Copy for AggregateId<A> {}

impl<A: ?Sized> PartialEq for AggregateId<A> {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl<A: ?Sized> Eq for AggregateId<A> {}

impl<A: ?Sized> core::hash::Hash for AggregateId<A> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.inner.hash(state);
    }
}

impl<A: ?Sized> Default for AggregateId<A> {
    fn default() -> Self {
        Self::new()
    }
}

impl<A: ?Sized> fmt::Debug for AggregateId<A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("AggregateId").field(&self.inner).finish()
    }
}

impl<A: ?Sized> fmt::Display for AggregateId<A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

/// Identifiant d'événement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EventId(pub Uuid);

impl EventId {
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }
}

impl Default for EventId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for EventId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Building;
    type BuildingId = AggregateId<Building>;

    struct Owner;
    type OwnerId = AggregateId<Owner>;

    #[test]
    fn aggregate_ids_are_unique() {
        let a = BuildingId::new();
        let b = BuildingId::new();
        assert_ne!(a, b);
    }

    #[test]
    fn aggregate_id_types_are_distinct_at_compile_time() {
        let _b: BuildingId = AggregateId::new();
        let _o: OwnerId = AggregateId::new();
        // Le code suivant ne doit PAS compiler — vérifié manuellement :
        // let mistaken: BuildingId = _o; // compile error: type mismatch
    }

    #[test]
    fn v7_ids_are_time_ordered() {
        let a = EventId::new();
        std::thread::sleep(std::time::Duration::from_millis(2));
        let b = EventId::new();
        assert!(a.0 < b.0, "UUID v7 should be time-ordered");
    }
}
