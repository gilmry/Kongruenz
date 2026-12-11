//! Agrégat `Resolution` — décision d'assemblée générale soumise au vote.
//!
//! Pièce maîtresse du domaine Koprogo : codifie les **4 régimes de majorité**
//! du droit belge de la copropriété (Art. 3.87 et 3.88 du Code civil, Livre 3).
//!
//! Migré depuis l'ancêtre <https://github.com/gilmry/koprogo>
//! (`backend/src/domain/entities/resolution.rs`), modernisé pour Kongruenz :
//! - erreurs typées (`KoprogoDomainError`) au lieu de `Result<_, String>`,
//! - `Decimal` partout (au lieu de `f64`),
//! - tolérance d'unanimité en constante nommée.

use kongruenz_kernel::ids::AggregateId;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::building::BuildingId;
use crate::error::KoprogoDomainError;

/// Marker pour l'agrégat `Resolution`.
pub struct Resolution;

/// Identifiant typé d'une résolution.
pub type ResolutionId = AggregateId<Resolution>;

/// Tolérance d'unanimité : un total ≥ 100 % − cette valeur (en pourcent
/// de tantièmes représentés) est considéré comme une unanimité atteinte.
///
/// Compense les erreurs d'arrondi sur les sommes de quotes-parts.
pub const UNANIMITY_TOLERANCE_PERCENT: Decimal = Decimal::from_parts(1, 0, 0, false, 2);
// = 0.01 %

/// Régime de majorité requis pour adopter une résolution.
///
/// Référence législative : **Code civil belge, Livre 3, articles 3.87 et 3.88**.
/// Chaque variante cite l'alinéa applicable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MajorityType {
    /// Majorité absolue : plus de 50 % des voix **exprimées** (présents +
    /// représentés ayant voté), pour les décisions courantes.
    ///
    /// Art. 3.87 CC §1.
    Absolute,

    /// Majorité des deux tiers des voix exprimées.
    ///
    /// Art. 3.88 §1, 1° CC — modifications statutaires, travaux non
    /// nécessaires excédant la conservation, etc.
    TwoThirds,

    /// Majorité des quatre cinquièmes des voix exprimées.
    ///
    /// Art. 3.88 §1, 2° CC — modification de la destination de l'immeuble,
    /// travaux importants, modification de la répartition des charges, etc.
    FourFifths,

    /// Unanimité des tantièmes représentés.
    ///
    /// Art. 3.88 §1, 3° CC — dissolution de la copropriété, modification
    /// de la structure même de l'immeuble.
    Unanimity,
}

impl MajorityType {
    /// Article du Code civil belge où la règle est définie.
    #[must_use]
    pub const fn legal_reference(self) -> &'static str {
        match self {
            Self::Absolute => "Art. 3.87 §1 CC",
            Self::TwoThirds => "Art. 3.88 §1, 1° CC",
            Self::FourFifths => "Art. 3.88 §1, 2° CC",
            Self::Unanimity => "Art. 3.88 §1, 3° CC",
        }
    }
}

/// Résultat d'un calcul de vote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionOutcome {
    Adopted,
    Rejected,
}

/// Compteurs d'un vote (en tantièmes).
///
/// Tous les tantièmes sont exprimés en **basis points** (1/10000) : 5000 =
/// 50,00 %. Cette représentation entière évite les erreurs d'arrondi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoteTally {
    pub yes: Decimal,
    pub no: Decimal,
    pub abstain: Decimal,
    /// Total des tantièmes représentés à l'AG (présents + procurations).
    pub total_present: Decimal,
}

impl VoteTally {
    #[must_use]
    pub fn expressed(&self) -> Decimal {
        self.yes + self.no
    }
}

/// Résolution soumise au vote.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolutionAggregate {
    id: ResolutionId,
    building_id: BuildingId,
    title: String,
    majority: MajorityType,
}

impl ResolutionAggregate {
    /// Construit une nouvelle résolution.
    pub fn new(
        id: ResolutionId,
        building_id: BuildingId,
        title: impl Into<String>,
        majority: MajorityType,
    ) -> Result<Self, KoprogoDomainError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(KoprogoDomainError::ResolutionTitleEmpty);
        }
        Ok(Self {
            id,
            building_id,
            title,
            majority,
        })
    }

    #[must_use]
    pub const fn id(&self) -> &ResolutionId {
        &self.id
    }

    #[must_use]
    pub const fn building_id(&self) -> &BuildingId {
        &self.building_id
    }

    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    #[must_use]
    pub const fn majority(&self) -> MajorityType {
        self.majority
    }

    /// Calcule le résultat du vote selon le régime de majorité.
    ///
    /// Algorithme migré depuis KoproGo
    /// (`backend/src/domain/entities/resolution.rs::calculate_result`).
    #[must_use]
    pub fn calculate_result(&self, tally: &VoteTally) -> ResolutionOutcome {
        let expressed = tally.expressed();
        match self.majority {
            MajorityType::Absolute => {
                // > 50 % des voix exprimées.
                if expressed.is_zero() {
                    return ResolutionOutcome::Rejected;
                }
                let half = expressed / Decimal::TWO;
                if tally.yes > half {
                    ResolutionOutcome::Adopted
                } else {
                    ResolutionOutcome::Rejected
                }
            }
            MajorityType::TwoThirds => {
                // ≥ 2/3 des voix exprimées.
                if expressed.is_zero() {
                    return ResolutionOutcome::Rejected;
                }
                let threshold = expressed * Decimal::TWO / Decimal::from(3);
                if tally.yes >= threshold {
                    ResolutionOutcome::Adopted
                } else {
                    ResolutionOutcome::Rejected
                }
            }
            MajorityType::FourFifths => {
                // ≥ 4/5 des voix exprimées.
                if expressed.is_zero() {
                    return ResolutionOutcome::Rejected;
                }
                let threshold = expressed * Decimal::from(4) / Decimal::from(5);
                if tally.yes >= threshold {
                    ResolutionOutcome::Adopted
                } else {
                    ResolutionOutcome::Rejected
                }
            }
            MajorityType::Unanimity => {
                // Unanimité (avec tolérance d'arrondi) ET aucun non/abstention
                // significative ET tous les tantièmes représentés ont voté oui.
                if tally.total_present.is_zero() {
                    return ResolutionOutcome::Rejected;
                }
                let pct_yes = tally.yes * Decimal::from(100) / tally.total_present;
                if pct_yes >= Decimal::from(100) - UNANIMITY_TOLERANCE_PERCENT {
                    ResolutionOutcome::Adopted
                } else {
                    ResolutionOutcome::Rejected
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tally(yes: i64, no: i64, abstain: i64, total: i64) -> VoteTally {
        VoteTally {
            yes: Decimal::from(yes),
            no: Decimal::from(no),
            abstain: Decimal::from(abstain),
            total_present: Decimal::from(total),
        }
    }

    fn make(majority: MajorityType) -> ResolutionAggregate {
        ResolutionAggregate::new(
            ResolutionId::new(),
            BuildingId::new(),
            "Travaux de toiture",
            majority,
        )
        .unwrap()
    }

    #[test]
    fn legal_reference_is_present_for_each_variant() {
        assert!(MajorityType::Absolute.legal_reference().contains("3.87"));
        assert!(
            MajorityType::TwoThirds
                .legal_reference()
                .contains("3.88 §1, 1°")
        );
        assert!(
            MajorityType::FourFifths
                .legal_reference()
                .contains("3.88 §1, 2°")
        );
        assert!(
            MajorityType::Unanimity
                .legal_reference()
                .contains("3.88 §1, 3°")
        );
    }

    #[test]
    fn absolute_majority_requires_strictly_more_than_half() {
        let r = make(MajorityType::Absolute);
        assert_eq!(
            r.calculate_result(&tally(50, 50, 0, 100)),
            ResolutionOutcome::Rejected
        );
        assert_eq!(
            r.calculate_result(&tally(51, 49, 0, 100)),
            ResolutionOutcome::Adopted
        );
    }

    #[test]
    fn two_thirds_requires_threshold() {
        let r = make(MajorityType::TwoThirds);
        // 600/900 exprimés ≈ 66.66 % → adopté (égalité au seuil 2/3)
        assert_eq!(
            r.calculate_result(&tally(600, 300, 0, 1000)),
            ResolutionOutcome::Adopted
        );
        // 599/900 < 2/3 → rejeté
        assert_eq!(
            r.calculate_result(&tally(599, 301, 0, 1000)),
            ResolutionOutcome::Rejected
        );
    }

    #[test]
    fn four_fifths_requires_threshold() {
        let r = make(MajorityType::FourFifths);
        assert_eq!(
            r.calculate_result(&tally(800, 200, 0, 1000)),
            ResolutionOutcome::Adopted
        );
        assert_eq!(
            r.calculate_result(&tally(799, 201, 0, 1000)),
            ResolutionOutcome::Rejected
        );
    }

    #[test]
    fn unanimity_within_tolerance() {
        let r = make(MajorityType::Unanimity);
        // 99.995 % ≥ 100 % − 0.01 % (tolérance) → adopté
        assert_eq!(
            r.calculate_result(&VoteTally {
                yes: Decimal::new(99995, 3),
                no: Decimal::ZERO,
                abstain: Decimal::ZERO,
                total_present: Decimal::from(100),
            }),
            ResolutionOutcome::Adopted
        );
        // 99 % < seuil → rejeté
        assert_eq!(
            r.calculate_result(&tally(99, 1, 0, 100)),
            ResolutionOutcome::Rejected
        );
    }

    #[test]
    fn zero_expressed_votes_is_rejected() {
        let r = make(MajorityType::Absolute);
        assert_eq!(
            r.calculate_result(&tally(0, 0, 100, 100)),
            ResolutionOutcome::Rejected
        );
    }

    #[test]
    fn empty_title_is_rejected() {
        let res = ResolutionAggregate::new(
            ResolutionId::new(),
            BuildingId::new(),
            "   ",
            MajorityType::Absolute,
        );
        assert!(matches!(res, Err(KoprogoDomainError::ResolutionTitleEmpty)));
    }
}
