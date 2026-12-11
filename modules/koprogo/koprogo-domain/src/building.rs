//! Agrégat `Building` (Immeuble en copropriété).
//!
//! Racine d'agrégat du module Koprogo. Garantit dans son constructeur
//! l'invariant légal belge **« la somme des tantièmes égale 100 % »**
//! (art. 3.84 et suivants du Code civil).

use kongruenz_kernel::ids::AggregateId;
use serde::{Deserialize, Serialize};

use crate::error::KoprogoDomainError;

/// Marker pour le typage statique de `BuildingId`.
pub struct Building;

/// Identifiant typé d'immeuble.
pub type BuildingId = AggregateId<Building>;

/// Tantième d'un lot, exprimé en centièmes-mille-ièmes (10 000 = 100,00 %).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Tantiemes(u32);

impl Tantiemes {
    /// Valeur représentant 100,00 %.
    pub const FULL: Self = Self(10_000);

    /// Construit un tantième en *centièmes-mille-ièmes*.
    pub const fn try_new(value: u32) -> Result<Self, KoprogoDomainError> {
        if value == 0 || value > Self::FULL.0 {
            return Err(KoprogoDomainError::TantiemesOutOfRange { value });
        }
        Ok(Self(value))
    }

    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }
}

/// Lot de copropriété.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Unit {
    pub label: String,
    pub tantiemes: Tantiemes,
}

/// Immeuble en copropriété — racine d'agrégat.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildingAggregate {
    id: BuildingId,
    address: String,
    units: Vec<Unit>,
}

impl BuildingAggregate {
    /// Construit un nouvel immeuble en vérifiant l'invariant légal.
    pub fn new(
        id: BuildingId,
        address: impl Into<String>,
        units: Vec<Unit>,
    ) -> Result<Self, KoprogoDomainError> {
        if units.is_empty() {
            return Err(KoprogoDomainError::BuildingMustHaveAtLeastOneUnit);
        }

        let total: u32 = units.iter().map(|u| u.tantiemes.raw()).sum();
        if total != Tantiemes::FULL.raw() {
            return Err(KoprogoDomainError::TantiemesMustSumTo100Percent {
                actual_in_basis_points: total,
            });
        }

        Ok(Self {
            id,
            address: address.into(),
            units,
        })
    }

    #[must_use]
    pub const fn id(&self) -> &BuildingId {
        &self.id
    }

    #[must_use]
    pub fn address(&self) -> &str {
        &self.address
    }

    #[must_use]
    pub fn units(&self) -> &[Unit] {
        &self.units
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(label: &str, t: u32) -> Unit {
        Unit {
            label: label.into(),
            tantiemes: Tantiemes::try_new(t).unwrap(),
        }
    }

    #[test]
    fn building_requires_tantiemes_to_sum_to_100_percent() {
        let id = BuildingId::new();
        let bad = BuildingAggregate::new(
            id,
            "rue de la Loi 16, 1000 Bruxelles",
            vec![unit("A1", 5000), unit("A2", 3000), unit("A3", 1500)],
        );
        assert!(matches!(
            bad,
            Err(KoprogoDomainError::TantiemesMustSumTo100Percent { .. })
        ));
    }

    #[test]
    fn building_succeeds_when_tantiemes_sum_to_100_percent() {
        let id = BuildingId::new();
        let ok = BuildingAggregate::new(
            id,
            "rue de la Loi 16, 1000 Bruxelles",
            vec![unit("A1", 5000), unit("A2", 3000), unit("A3", 2000)],
        );
        assert!(ok.is_ok());
        assert_eq!(ok.unwrap().units().len(), 3);
    }

    #[test]
    fn building_must_have_at_least_one_unit() {
        let id = BuildingId::new();
        let bad = BuildingAggregate::new(id, "addr", vec![]);
        assert!(matches!(
            bad,
            Err(KoprogoDomainError::BuildingMustHaveAtLeastOneUnit)
        ));
    }

    #[test]
    fn tantiemes_zero_is_invalid() {
        assert!(Tantiemes::try_new(0).is_err());
    }

    #[test]
    fn tantiemes_over_100_percent_is_invalid() {
        assert!(Tantiemes::try_new(10_001).is_err());
    }
}
