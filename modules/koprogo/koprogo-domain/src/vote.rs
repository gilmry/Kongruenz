//! Agrégat `Vote` — vote individuel d'un copropriétaire.
//!
//! **Cohérence Decimal** : à la différence de l'ancêtre KoproGo
//! (`vote.rs::voting_power: f64`), Kongruenz utilise `Decimal` pour le
//! pouvoir de vote — conformément à l'ADR-002 (Decimal partout sauf `IoT`).
//! `f64` est banni du métier.

use kongruenz_kernel::ids::AggregateId;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::KoprogoDomainError;
use crate::resolution::ResolutionId;

pub struct Owner;
pub type OwnerId = AggregateId<Owner>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoteChoice {
    Yes,
    No,
    Abstain,
}

/// Vote individuel.
///
/// Invariants :
/// - `voting_power` ∈ ]0, `10_000`] (basis points) ;
/// - si procuration : `proxy_id != owner_id` (interdiction d'auto-procuration).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vote {
    pub resolution_id: ResolutionId,
    pub owner_id: OwnerId,
    pub proxy_id: Option<OwnerId>,
    pub choice: VoteChoice,
    /// Tantièmes mobilisés par ce vote, en basis points (10 000 = 100,00 %).
    pub voting_power: Decimal,
}

impl Vote {
    pub fn new(
        resolution_id: ResolutionId,
        owner_id: OwnerId,
        proxy_id: Option<OwnerId>,
        choice: VoteChoice,
        voting_power: Decimal,
    ) -> Result<Self, KoprogoDomainError> {
        if voting_power <= Decimal::ZERO || voting_power > Decimal::from(10_000) {
            return Err(KoprogoDomainError::TantiemesOutOfRange {
                value: voting_power.try_into().unwrap_or(0),
            });
        }
        if let Some(p) = proxy_id {
            if p == owner_id {
                return Err(KoprogoDomainError::SelfProxy);
            }
        }
        Ok(Self {
            resolution_id,
            owner_id,
            proxy_id,
            choice,
            voting_power,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn self_proxy_is_rejected() {
        let owner = OwnerId::new();
        let res = Vote::new(
            ResolutionId::new(),
            owner,
            Some(owner),
            VoteChoice::Yes,
            Decimal::from(100),
        );
        assert!(matches!(res, Err(KoprogoDomainError::SelfProxy)));
    }

    #[test]
    fn voting_power_above_full_tantiemes_is_rejected() {
        let res = Vote::new(
            ResolutionId::new(),
            OwnerId::new(),
            None,
            VoteChoice::Yes,
            Decimal::from(10_001),
        );
        assert!(matches!(
            res,
            Err(KoprogoDomainError::TantiemesOutOfRange { .. })
        ));
    }

    #[test]
    fn zero_voting_power_is_rejected() {
        let res = Vote::new(
            ResolutionId::new(),
            OwnerId::new(),
            None,
            VoteChoice::Abstain,
            Decimal::ZERO,
        );
        assert!(res.is_err());
    }

    #[test]
    fn proxy_vote_is_accepted_when_distinct() {
        let res = Vote::new(
            ResolutionId::new(),
            OwnerId::new(),
            Some(OwnerId::new()),
            VoteChoice::Yes,
            Decimal::from(500),
        );
        assert!(res.is_ok());
    }
}
