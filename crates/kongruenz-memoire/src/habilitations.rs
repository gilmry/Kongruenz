//! Registre d'habilitations en mémoire du processus (ADR-012, tranche).
//!
//! Un `jti` reçoit une seule habilitation : un second dépôt différent est refusé (un jeton ne
//! change pas de droits). Les habilitations expirées restent lisibles jusqu'à la purge, pour que
//! le refus dise « expirée » et non « absente ».

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;
use kongruenz_kernel::enveloppe::JetonId;
use kongruenz_kernel::habilitation::{ErreurHabilitation, Habilitation, Habilitations};
use kongruenz_kernel::time::OccurredAt;

/// Registre en mémoire, borné par l'expiration de chaque habilitation.
#[derive(Debug, Default)]
pub struct HabilitationsMemoire {
    registre: Mutex<BTreeMap<JetonId, Habilitation>>,
}

impl HabilitationsMemoire {
    /// Un registre vide.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Retire les habilitations expirées avant `avant` ; rend leur nombre.
    pub fn purger(&self, avant: OccurredAt) -> usize {
        let mut r = self.registre.lock().unwrap_or_else(PoisonError::into_inner);
        let n = r.len();
        r.retain(|_, h| h.expire_le.0 > avant.0);
        n - r.len()
    }

    /// Nombre d'habilitations tenues.
    #[must_use]
    pub fn len(&self) -> usize {
        self.registre
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    /// Vrai si le registre est vide.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[async_trait]
impl Habilitations for HabilitationsMemoire {
    async fn deposer(&self, jti: JetonId, h: Habilitation) -> Result<(), ErreurHabilitation> {
        let mut r = self.registre.lock().unwrap_or_else(PoisonError::into_inner);
        let resultat = match r.get(&jti) {
            Some(existante) if *existante != h => Err(ErreurHabilitation::Discordante),
            Some(_) => Ok(()),
            None => {
                r.insert(jti, h);
                Ok(())
            }
        };
        drop(r);
        resultat
    }

    async fn lire(&self, jti: &JetonId) -> Result<Option<Habilitation>, ErreurHabilitation> {
        Ok(self
            .registre
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(jti)
            .cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone, Utc};
    use kongruenz_kernel::enveloppe::{ActeurId, NatureActeur, Role};
    use kongruenz_kernel::habilitation::{Niveau, Portee};

    fn t(s: i64) -> OccurredAt {
        OccurredAt(Utc.with_ymd_and_hms(2026, 12, 12, 10, 0, 0).unwrap() + Duration::seconds(s))
    }

    fn hab(niveau: u8, exp: i64) -> Habilitation {
        Habilitation {
            sujet: ActeurId::try_from("sujet-fictif-1").unwrap(),
            nature_acteur: NatureActeur::Personne,
            role: Role::try_from("associe").unwrap(),
            portees: [Portee::try_from("associe.rfc.consentir").unwrap()].into(),
            niveau: Niveau(niveau),
            expire_le: t(exp),
            emis_le: t(exp - 300),
            session: None,
        }
    }

    // @happy et @security — dépôt, relecture ; un jti ne change pas de droits.
    #[tokio::test]
    async fn depot_relecture_et_pas_de_substitution() {
        let r = HabilitationsMemoire::new();
        let jti = JetonId::try_from("jti-fictif-1").unwrap();
        r.deposer(jti.clone(), hab(2, 300)).await.unwrap();
        assert_eq!(r.deposer(jti.clone(), hab(2, 300)).await, Ok(()));
        assert_eq!(
            r.deposer(jti.clone(), hab(3, 300)).await,
            Err(ErreurHabilitation::Discordante)
        );
        assert_eq!(r.lire(&jti).await.unwrap(), Some(hab(2, 300)));
        let inconnu = JetonId::try_from("jti-fictif-2").unwrap();
        assert_eq!(r.lire(&inconnu).await.unwrap(), None);
    }

    // @edge — la purge ne retire que les expirées.
    #[tokio::test]
    async fn purge_bornee_par_exp() {
        let r = HabilitationsMemoire::new();
        r.deposer(JetonId::try_from("a").unwrap(), hab(2, 10))
            .await
            .unwrap();
        r.deposer(JetonId::try_from("b").unwrap(), hab(2, 300))
            .await
            .unwrap();
        assert_eq!(r.purger(t(10)), 1);
        assert_eq!(r.len(), 1);
        assert!(
            r.lire(&JetonId::try_from("b").unwrap())
                .await
                .unwrap()
                .is_some()
        );
    }
}
