//! Helpers de test partagés par tous les modules Kongruenz.
//!
//! Frugal par convention : tout ajout ici doit servir au moins **deux**
//! modules. Sinon, le helper reste dans le module concerné.

use chrono::{TimeZone, Utc};
use kongruenz_kernel::time::{FixedClock, OccurredAt};

/// Une horloge fixée à `2026-01-01T00:00:00Z` — utile pour des tests
/// déterministes qui ne dépendent pas de la date courante.
#[must_use]
pub fn frozen_clock_2026() -> FixedClock {
    let dt = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    FixedClock::new(OccurredAt::from_datetime(dt))
}

#[cfg(test)]
mod tests {
    use super::*;
    use kongruenz_kernel::time::Clock;

    #[test]
    fn frozen_clock_is_deterministic() {
        let c = frozen_clock_2026();
        assert_eq!(c.now(), c.now());
    }
}
