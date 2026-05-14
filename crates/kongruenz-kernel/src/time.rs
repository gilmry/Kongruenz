//! Horloge injectable.
//!
//! Le domaine n'utilise **jamais** `Utc::now()` directement : il dépend du
//! trait [`Clock`]. Cela permet d'injecter une [`FixedClock`] dans les tests
//! et de garantir le déterminisme.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Horodatage d'un événement (UTC, précision microseconde).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OccurredAt(pub DateTime<Utc>);

impl OccurredAt {
    #[must_use]
    pub const fn from_datetime(dt: DateTime<Utc>) -> Self {
        Self(dt)
    }

    #[must_use]
    pub const fn as_datetime(&self) -> &DateTime<Utc> {
        &self.0
    }
}

/// Source d'horodatage. Toujours injectée — jamais `Utc::now()` direct
/// dans le domaine.
pub trait Clock: Send + Sync {
    fn now(&self) -> OccurredAt;
}

/// Horloge système (à utiliser en production).
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> OccurredAt {
        OccurredAt(Utc::now())
    }
}

/// Horloge fixe (à utiliser dans les tests).
#[derive(Debug, Clone, Copy)]
pub struct FixedClock(pub OccurredAt);

impl FixedClock {
    #[must_use]
    pub const fn new(at: OccurredAt) -> Self {
        Self(at)
    }
}

impl Clock for FixedClock {
    fn now(&self) -> OccurredAt {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn system_clock_is_monotonic_enough() {
        let clock = SystemClock;
        let a = clock.now();
        std::thread::sleep(std::time::Duration::from_millis(2));
        let b = clock.now();
        assert!(b >= a);
    }

    #[test]
    fn fixed_clock_is_deterministic() {
        let frozen = Utc.with_ymd_and_hms(2026, 5, 14, 12, 0, 0).unwrap();
        let clock = FixedClock::new(OccurredAt::from_datetime(frozen));
        assert_eq!(clock.now(), clock.now());
    }
}
