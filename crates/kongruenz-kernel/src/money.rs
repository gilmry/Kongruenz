//! Value object [`Money`] : montant + devise ISO 4217.
//!
//! Décimal exact (pas de flottant). Une opération arithmétique entre deux
//! [`Money`] de devises différentes est une **erreur métier** — pas une
//! conversion implicite.

use crate::result::{KernelError, KernelResult};
use core::fmt;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Devise ISO 4217 (code à 3 lettres).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Currency([u8; 3]);

impl Currency {
    /// Construit une [`Currency`] à partir d'un code ISO 4217 (`"EUR"`, `"TND"`…).
    pub fn try_new(code: &str) -> KernelResult<Self> {
        if code.len() != 3 {
            return Err(KernelError::Validation(format!(
                "currency must be 3 chars, got: {code:?}"
            )));
        }
        if !code.chars().all(|c| c.is_ascii_uppercase()) {
            return Err(KernelError::Validation(format!(
                "currency must be uppercase ASCII, got: {code:?}"
            )));
        }
        let bytes = code.as_bytes();
        Ok(Self([bytes[0], bytes[1], bytes[2]]))
    }

    #[must_use]
    pub fn code(&self) -> &str {
        // SAFETY : validé par `try_new`, contient uniquement de l'ASCII uppercase.
        core::str::from_utf8(&self.0).unwrap_or("???")
    }

    pub const EUR: Self = Self([b'E', b'U', b'R']);
    pub const TND: Self = Self([b'T', b'N', b'D']);
    pub const USD: Self = Self([b'U', b'S', b'D']);
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// Montant monétaire avec devise.
///
/// Invariant : les opérations arithmétiques exigent la même devise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    amount: Decimal,
    currency: Currency,
}

impl Money {
    #[must_use]
    pub const fn new(amount: Decimal, currency: Currency) -> Self {
        Self { amount, currency }
    }

    #[must_use]
    pub const fn amount(&self) -> Decimal {
        self.amount
    }

    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.currency
    }

    pub fn try_add(self, other: Self) -> KernelResult<Self> {
        if self.currency != other.currency {
            return Err(KernelError::Validation(format!(
                "cannot add {} and {}",
                self.currency, other.currency
            )));
        }
        Ok(Self {
            amount: self.amount + other.amount,
            currency: self.currency,
        })
    }

    pub fn try_sub(self, other: Self) -> KernelResult<Self> {
        if self.currency != other.currency {
            return Err(KernelError::Validation(format!(
                "cannot sub {} and {}",
                self.currency, other.currency
            )));
        }
        Ok(Self {
            amount: self.amount - other.amount,
            currency: self.currency,
        })
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn currency_validates_iso_4217() {
        assert!(Currency::try_new("EUR").is_ok());
        assert!(Currency::try_new("TND").is_ok());
        assert!(Currency::try_new("eur").is_err());
        assert!(Currency::try_new("EU").is_err());
        assert!(Currency::try_new("EURO").is_err());
    }

    #[test]
    fn add_same_currency_works() {
        let a = Money::new(Decimal::new(100, 0), Currency::EUR);
        let b = Money::new(Decimal::new(250, 0), Currency::EUR);
        let sum = a.try_add(b).unwrap();
        assert_eq!(sum.amount(), Decimal::new(350, 0));
        assert_eq!(sum.currency(), Currency::EUR);
    }

    #[test]
    fn add_different_currencies_fails() {
        let a = Money::new(Decimal::new(100, 0), Currency::EUR);
        let b = Money::new(Decimal::new(100, 0), Currency::TND);
        let res = a.try_add(b);
        assert!(matches!(res, Err(KernelError::Validation(_))));
    }
}
