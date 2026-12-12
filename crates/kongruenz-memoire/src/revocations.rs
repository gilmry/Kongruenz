//! Révocations en mémoire du processus (ADR-012, story 1.10, tranche).
//!
//! Une déconnexion se garde jusqu'à `avant` + la durée de rétention, puis se purge : la rétention
//! est l'expiration maximale des jetons d'accès, tolérance comprise. Au-delà, tout jeton émis
//! jusqu'à la déconnexion a expiré et le refus « expirée » suffit.

use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;
use chrono::Duration;
use kongruenz_kernel::habilitation::Habilitation;
use kongruenz_kernel::revocation::{Deconnexion, ErreurRevocation, Revocations, revoque_par};
use kongruenz_kernel::time::OccurredAt;

/// Registre des déconnexions reçues, borné par la rétention.
#[derive(Debug)]
pub struct RevocationsMemoire {
    retention: Duration,
    tenues: Mutex<Vec<Deconnexion>>,
}

impl RevocationsMemoire {
    /// Un registre vide ; `retention` : durée de vie maximale d'un jeton d'accès, tolérance
    /// comprise.
    #[must_use]
    pub const fn new(retention: Duration) -> Self {
        Self {
            retention,
            tenues: Mutex::new(Vec::new()),
        }
    }

    /// Retire les déconnexions dont la rétention est échue à `maintenant` ; rend leur nombre.
    pub fn purger(&self, maintenant: OccurredAt) -> usize {
        let mut t = self.tenues.lock().unwrap_or_else(PoisonError::into_inner);
        let n = t.len();
        t.retain(|d| d.avant().0 + self.retention > maintenant.0);
        n - t.len()
    }

    /// Nombre de déconnexions tenues.
    #[must_use]
    pub fn len(&self) -> usize {
        self.tenues
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    /// Vrai si aucune déconnexion n'est tenue.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait]
impl Revocations for RevocationsMemoire {
    async fn revoquer(&self, deconnexion: Deconnexion) -> Result<(), ErreurRevocation> {
        self.tenues
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(deconnexion);
        Ok(())
    }

    async fn est_revoque(&self, habilitation: &Habilitation) -> Result<bool, ErreurRevocation> {
        Ok(self
            .tenues
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .any(|d| revoque_par(d, habilitation)))
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use kongruenz_kernel::enveloppe::{ActeurId, NatureActeur, Role, SessionId};
    use kongruenz_kernel::habilitation::{Niveau, Portee};

    use super::*;

    fn t(s: i64) -> OccurredAt {
        OccurredAt(Utc.with_ymd_and_hms(2026, 12, 12, 10, 0, 0).unwrap() + Duration::seconds(s))
    }

    fn hab(emis: i64, sid: &str) -> Habilitation {
        Habilitation {
            sujet: ActeurId::try_from("sujet-fictif-1").unwrap(),
            nature_acteur: NatureActeur::Personne,
            role: Role::try_from("associe").unwrap(),
            portees: [Portee::try_from("associe.rfc.consentir").unwrap()].into(),
            niveau: Niveau(2),
            expire_le: t(emis + 300),
            emis_le: t(emis),
            session: Some(SessionId::try_from(sid).unwrap()),
        }
    }

    fn sujet_seul(avant: i64) -> Deconnexion {
        Deconnexion::new(
            Some(ActeurId::try_from("sujet-fictif-1").unwrap()),
            None,
            t(avant),
        )
        .unwrap()
    }

    // @happy @edge — déconnexion reçue : le jeton émis avant est révoqué, celui émis après
    // (nouvelle connexion) est accepté.
    #[tokio::test]
    async fn revoque_puis_accepte_le_jeton_suivant() {
        let r = RevocationsMemoire::new(Duration::seconds(330));
        assert_eq!(r.est_revoque(&hab(0, "sid-fictif-1")).await, Ok(false));
        r.revoquer(sujet_seul(10)).await.unwrap();
        assert_eq!(r.est_revoque(&hab(0, "sid-fictif-1")).await, Ok(true));
        assert_eq!(r.est_revoque(&hab(11, "sid-fictif-2")).await, Ok(false));
        let session = Deconnexion::new(
            None,
            Some(SessionId::try_from("sid-fictif-2").unwrap()),
            t(20),
        )
        .unwrap();
        r.revoquer(session).await.unwrap();
        assert_eq!(r.est_revoque(&hab(11, "sid-fictif-2")).await, Ok(true));
        assert_eq!(r.len(), 2);
    }

    // @edge — purge à `avant` + rétention : gardée jusqu'à la borne exclue, retirée à la borne.
    #[tokio::test]
    async fn purge_apres_la_retention() {
        let r = RevocationsMemoire::new(Duration::seconds(330));
        r.revoquer(sujet_seul(10)).await.unwrap();
        r.revoquer(sujet_seul(100)).await.unwrap();
        assert_eq!(r.purger(t(339)), 0);
        assert_eq!(r.est_revoque(&hab(0, "sid-fictif-1")).await, Ok(true));
        assert_eq!(r.purger(t(340)), 1);
        assert_eq!(r.len(), 1);
        assert_eq!(r.purger(t(430)), 1);
        assert!(r.is_empty());
    }
}
