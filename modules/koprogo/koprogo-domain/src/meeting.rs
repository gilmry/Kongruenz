//! Agrégat `Meeting` — assemblée générale de copropriété.
//!
//! Codifie le **quorum** légal belge (Art. 3.87 §5 CC) : sauf seconde
//! convocation, l'AG ne peut délibérer valablement que si plus de la moitié
//! des tantièmes sont représentés.
//!
//! Migré depuis l'ancêtre KoproGo
//! (`backend/src/domain/entities/meeting.rs`), avec `Decimal` strict.

use kongruenz_kernel::ids::AggregateId;
use serde::{Deserialize, Serialize};

use crate::building::BuildingId;
use crate::error::KoprogoDomainError;

/// Marker pour l'agrégat `Meeting`.
pub struct Meeting;

pub type MeetingId = AggregateId<Meeting>;

/// Quorum requis : seuil de tantièmes représentés à l'AG en *basis points*
/// (10 000 = 100 %). Ce seuil est dépassé strictement par `present > 5000`.
pub const QUORUM_THRESHOLD_BASIS_POINTS: u32 = 5000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeetingType {
    /// Convocation ordinaire.
    First,
    /// Seconde convocation, sans condition de quorum (Art. 3.87 §5 CC).
    Second,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeetingAggregate {
    id: MeetingId,
    building_id: BuildingId,
    meeting_type: MeetingType,
    agenda: Vec<String>,
}

impl MeetingAggregate {
    pub fn new(
        id: MeetingId,
        building_id: BuildingId,
        meeting_type: MeetingType,
        agenda: Vec<String>,
    ) -> Result<Self, KoprogoDomainError> {
        if agenda.is_empty() {
            return Err(KoprogoDomainError::MeetingMustHaveAgenda);
        }
        Ok(Self {
            id,
            building_id,
            meeting_type,
            agenda,
        })
    }

    #[must_use]
    pub const fn id(&self) -> &MeetingId {
        &self.id
    }

    #[must_use]
    pub const fn building_id(&self) -> &BuildingId {
        &self.building_id
    }

    #[must_use]
    pub const fn meeting_type(&self) -> MeetingType {
        self.meeting_type
    }

    #[must_use]
    pub fn agenda(&self) -> &[String] {
        &self.agenda
    }

    /// Vérifie le quorum légal pour valider la délibération.
    ///
    /// **Art. 3.87 §5 du Code civil belge** : à la première convocation, le
    /// quorum est atteint lorsque plus de la moitié des tantièmes sont
    /// représentés. À la seconde convocation, l'AG délibère valablement
    /// quelle que soit la quotité représentée.
    ///
    /// `present_basis_points` : somme des tantièmes des copropriétaires
    /// présents ou représentés, en centièmes-mille-ièmes (10 000 = 100 %).
    pub const fn validate_quorum(
        &self,
        present_basis_points: u32,
    ) -> Result<(), KoprogoDomainError> {
        if matches!(self.meeting_type, MeetingType::Second) {
            return Ok(());
        }
        if present_basis_points > QUORUM_THRESHOLD_BASIS_POINTS {
            Ok(())
        } else {
            Err(KoprogoDomainError::QuorumNotReached {
                present_basis_points,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(meeting_type: MeetingType) -> MeetingAggregate {
        MeetingAggregate::new(
            MeetingId::new(),
            BuildingId::new(),
            meeting_type,
            vec!["Approbation des comptes".into()],
        )
        .unwrap()
    }

    #[test]
    fn first_convocation_requires_strict_majority_of_tantiemes() {
        let m = make(MeetingType::First);
        assert!(m.validate_quorum(5001).is_ok());
        assert!(m.validate_quorum(10_000).is_ok());

        // Exactement 50 % n'est PAS plus de la moitié.
        let err = m.validate_quorum(5000).unwrap_err();
        assert!(matches!(
            err,
            KoprogoDomainError::QuorumNotReached {
                present_basis_points: 5000
            }
        ));
    }

    #[test]
    fn second_convocation_has_no_quorum() {
        let m = make(MeetingType::Second);
        assert!(m.validate_quorum(0).is_ok());
        assert!(m.validate_quorum(1).is_ok());
    }

    #[test]
    fn agenda_cannot_be_empty() {
        let res = MeetingAggregate::new(
            MeetingId::new(),
            BuildingId::new(),
            MeetingType::First,
            vec![],
        );
        assert!(matches!(
            res,
            Err(KoprogoDomainError::MeetingMustHaveAgenda)
        ));
    }
}
