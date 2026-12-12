//! Vérificateur de jetons fictif (architecture § 3) : une table de jetons fictifs connus. Pour
//! les tests et le développement seulement ; Keycloak et son JWKS le remplacent (story 1.8).

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;
use kongruenz_kernel::habilitation::{ErreurJeton, JetonVerifie, VerificateurJeton};

/// Rend, pour chaque jeton fictif connu, son verdict ; un jeton inconnu est invalide.
#[derive(Default)]
pub struct VerificateurFictif {
    jetons: Mutex<HashMap<String, Result<JetonVerifie, ErreurJeton>>>,
}

impl std::fmt::Debug for VerificateurFictif {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let n = self
            .jetons
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len();
        f.debug_struct("VerificateurFictif")
            .field("jetons", &n)
            .finish()
    }
}

impl VerificateurFictif {
    /// Un vérificateur qui ne connaît aucun jeton.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Le jeton fictif `jeton` rendra `verdict`.
    #[must_use]
    pub fn avec(self, jeton: &str, verdict: Result<JetonVerifie, ErreurJeton>) -> Self {
        self.jetons
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(jeton.to_owned(), verdict);
        self
    }
}

#[async_trait]
impl VerificateurJeton for VerificateurFictif {
    async fn verifier(&self, jeton_brut: &str) -> Result<JetonVerifie, ErreurJeton> {
        self.jetons
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(jeton_brut)
            .cloned()
            .unwrap_or(Err(ErreurJeton::Invalide))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use kongruenz_kernel::enveloppe::{ActeurId, JetonId, NatureActeur, Role};
    use kongruenz_kernel::habilitation::{
        Habilitation, Habilitations, Niveau, Portee, verifier_et_deposer,
    };
    use kongruenz_kernel::time::OccurredAt;

    use super::*;
    use crate::HabilitationsMemoire;

    fn droits(niveau: u8) -> JetonVerifie {
        JetonVerifie {
            jti: JetonId::try_from("jti-fictif-1").unwrap(),
            habilitation: Habilitation {
                sujet: ActeurId::try_from("sujet-fictif-1").unwrap(),
                nature_acteur: NatureActeur::Personne,
                role: Role::try_from("associe").unwrap(),
                portees: BTreeSet::from([Portee::try_from("associe.rfc.consentir").unwrap()]),
                niveau: Niveau(niveau),
                expire_le: OccurredAt(
                    chrono::TimeZone::with_ymd_and_hms(&chrono::Utc, 2026, 12, 12, 11, 0, 0)
                        .unwrap(),
                ),
                emis_le: OccurredAt(
                    chrono::TimeZone::with_ymd_and_hms(&chrono::Utc, 2026, 12, 12, 10, 55, 0)
                        .unwrap(),
                ),
                session: None,
            },
        }
    }

    // @happy @negative @security — un jeton valide dépose ses droits sous son jti ; un refus
    // ne dépose rien ; un même jti qui porterait d'autres droits est invalide.
    #[tokio::test]
    async fn verifier_puis_deposer() {
        let v = VerificateurFictif::new()
            .avec("valide", Ok(droits(2)))
            .avec("autres-droits", Ok(droits(3)))
            .avec("expire", Err(ErreurJeton::Expire))
            .avec("revoque", Err(ErreurJeton::Revoque));
        let r = HabilitationsMemoire::new();
        let jti = verifier_et_deposer(&v, &r, "valide").await.unwrap();
        assert_eq!(r.lire(&jti).await, Ok(Some(droits(2).habilitation)));
        for (jeton, attendu) in [
            ("expire", ErreurJeton::Expire),
            ("revoque", ErreurJeton::Revoque),
            ("inconnu", ErreurJeton::Invalide),
            ("autres-droits", ErreurJeton::Invalide),
        ] {
            assert_eq!(
                (jeton, verifier_et_deposer(&v, &r, jeton).await),
                (jeton, Err(attendu))
            );
        }
        assert_eq!(r.len(), 1);
        assert_eq!(r.lire(&jti).await, Ok(Some(droits(2).habilitation)));
        let affiche = format!("{v:?}");
        assert!(!affiche.contains("valide"));
    }
}
