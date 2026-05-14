//! Value object [`EmailAddress`].
//!
//! Validation **minimale et frugale** : la RFC 5321 est trop laxiste pour
//! servir d'invariant utile, et trop stricte pour être implémentée à la main.
//! On valide la structure de base (`local@domain`, pas d'espaces, pas vide,
//! TLD ≥ 2 chars) et on délègue la validation forte au moment de l'envoi.

use crate::result::{KernelError, KernelResult};
use core::fmt;
use serde::{Deserialize, Serialize};

/// Adresse e-mail validée à la construction.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EmailAddress(String);

impl EmailAddress {
    /// Construit une [`EmailAddress`] en validant la structure de base.
    pub fn try_new(raw: impl Into<String>) -> KernelResult<Self> {
        let raw = raw.into();
        let trimmed = raw.trim();

        if trimmed.is_empty() {
            return Err(KernelError::Validation("email is empty".into()));
        }

        let parts: Vec<&str> = trimmed.split('@').collect();
        if parts.len() != 2 {
            return Err(KernelError::Validation(format!(
                "email must contain exactly one '@', got: {raw:?}"
            )));
        }

        let (local, domain) = (parts[0], parts[1]);

        if local.is_empty() || domain.is_empty() {
            return Err(KernelError::Validation(format!(
                "email local or domain is empty in: {raw:?}"
            )));
        }

        if trimmed.chars().any(char::is_whitespace) {
            return Err(KernelError::Validation(format!(
                "email contains whitespace: {raw:?}"
            )));
        }

        // Au moins un point dans le domaine, dont la partie de tête > 0 chars
        // et la partie de queue (TLD) ≥ 2 chars.
        let domain_parts: Vec<&str> = domain.split('.').collect();
        if domain_parts.len() < 2 {
            return Err(KernelError::Validation(format!(
                "email domain missing TLD: {raw:?}"
            )));
        }
        if domain_parts.iter().any(|p| p.is_empty()) {
            return Err(KernelError::Validation(format!(
                "email domain has empty label: {raw:?}"
            )));
        }
        if domain_parts.last().map(|tld| tld.len()).unwrap_or(0) < 2 {
            return Err(KernelError::Validation(format!(
                "email TLD must be ≥ 2 chars: {raw:?}"
            )));
        }

        Ok(Self(trimmed.to_lowercase()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for EmailAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_emails() {
        assert!(EmailAddress::try_new("alice@example.com").is_ok());
        assert!(EmailAddress::try_new("syndic@koprogo.be").is_ok());
        assert!(EmailAddress::try_new("a.b+c@sub.example.co.uk").is_ok());
    }

    #[test]
    fn invalid_emails() {
        assert!(EmailAddress::try_new("").is_err());
        assert!(EmailAddress::try_new("no-at-sign").is_err());
        assert!(EmailAddress::try_new("@nolocal.com").is_err());
        assert!(EmailAddress::try_new("nodomain@").is_err());
        assert!(EmailAddress::try_new("two@@signs.com").is_err());
        assert!(EmailAddress::try_new("no.tld@host").is_err());
        assert!(EmailAddress::try_new("tld.too.short@host.x").is_err());
        assert!(EmailAddress::try_new("white space@host.com").is_err());
    }

    #[test]
    fn lowercases_and_trims() {
        let e = EmailAddress::try_new("  Alice@EXAMPLE.COM  ").unwrap();
        assert_eq!(e.as_str(), "alice@example.com");
    }
}
