//! Ponts des ports de l'adaptateur vers les ports du noyau (story 4.5b, attente-4.5 E-1).
//!
//! - [`JetonsNoyau`] : le `VerificateurJeton` du noyau (Keycloak, story 1.8) vérifie le jeton ;
//!   son habilitation est déposée sous son `jti` au port `Habilitations` (ADR-012), puis
//!   l'émetteur est rendu. Le jeton lui-même n'entre jamais dans l'enveloppe.
//! - [`RevocationsNoyau`] : le `VerificateurDeconnexion` du noyau (story 1.10) vérifie le
//!   `logout_token`, puis la déconnexion s'inscrit au port `Revocations`, **le même** que celui
//!   que le service relit à chaque commande (A-14, option A).
//!
//! Une panne (clés du royaume, registre) rend [`RefusJeton::Indisponible`] : ce n'est pas un
//! refus, l'adaptateur répond 500 sans corps, jamais 401.

use std::sync::Arc;

use associe_application::Emetteur;
use async_trait::async_trait;
use kongruenz_kernel::habilitation::{
    ErreurJeton, Habilitations, JetonVerifie, verifier_et_deposer,
};
use kongruenz_kernel::revocation::{self, VerificateurDeconnexion, recevoir_deconnexion};

use crate::{RefusJeton, Revocations, VerificateurJeton};

impl From<ErreurJeton> for RefusJeton {
    fn from(e: ErreurJeton) -> Self {
        match e {
            ErreurJeton::Invalide => Self::Invalide,
            ErreurJeton::Expire => Self::Expire,
            ErreurJeton::Revoque => Self::Revoque,
            ErreurJeton::Indisponible => Self::Indisponible,
        }
    }
}

/// Le vérificateur de jetons du noyau et le registre des habilitations, vus par l'adaptateur.
pub struct JetonsNoyau {
    verificateur: Arc<dyn kongruenz_kernel::habilitation::VerificateurJeton>,
    habilitations: Arc<dyn Habilitations>,
}

impl std::fmt::Debug for JetonsNoyau {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JetonsNoyau").finish_non_exhaustive()
    }
}

impl JetonsNoyau {
    #[must_use]
    pub fn new(
        verificateur: Arc<dyn kongruenz_kernel::habilitation::VerificateurJeton>,
        habilitations: Arc<dyn Habilitations>,
    ) -> Self {
        Self {
            verificateur,
            habilitations,
        }
    }
}

/// Le vérificateur du noyau, dont on garde l'habilitation vérifiée pour en tirer l'émetteur.
struct Retenu<'a> {
    verificateur: &'a dyn kongruenz_kernel::habilitation::VerificateurJeton,
    vu: std::sync::Mutex<Option<JetonVerifie>>,
}

#[async_trait]
impl kongruenz_kernel::habilitation::VerificateurJeton for Retenu<'_> {
    async fn verifier(&self, jeton_brut: &str) -> Result<JetonVerifie, ErreurJeton> {
        let v = self.verificateur.verifier(jeton_brut).await?;
        *self
            .vu
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(v.clone());
        Ok(v)
    }
}

#[async_trait]
impl VerificateurJeton for JetonsNoyau {
    async fn verifier(&self, jeton: &str) -> Result<Emetteur, RefusJeton> {
        let retenu = Retenu {
            verificateur: self.verificateur.as_ref(),
            vu: std::sync::Mutex::new(None),
        };
        // Vérification et dépôt par la routine du noyau : un `jti` qui porte déjà d'autres
        // droits est refusé, un registre en panne est une panne.
        let jti = verifier_et_deposer(&retenu, self.habilitations.as_ref(), jeton).await?;
        let h = retenu
            .vu
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .ok_or(RefusJeton::Indisponible)?
            .habilitation;
        Ok(Emetteur {
            acteur: h.sujet,
            nature: h.nature_acteur,
            role: h.role,
            jeton_id: jti,
        })
    }
}

/// Le vérificateur de déconnexions du noyau et le registre des révocations, vus par
/// l'adaptateur (`POST /v1/revocations`).
pub struct RevocationsNoyau {
    verificateur: Arc<dyn VerificateurDeconnexion>,
    registre: Arc<dyn revocation::Revocations>,
}

impl std::fmt::Debug for RevocationsNoyau {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RevocationsNoyau").finish_non_exhaustive()
    }
}

impl RevocationsNoyau {
    /// `registre` : celui que relit le service de l'associé.
    #[must_use]
    pub fn new(
        verificateur: Arc<dyn VerificateurDeconnexion>,
        registre: Arc<dyn revocation::Revocations>,
    ) -> Self {
        Self {
            verificateur,
            registre,
        }
    }
}

#[async_trait]
impl Revocations for RevocationsNoyau {
    async fn inscrire(&self, logout_token: &str) -> Result<(), RefusJeton> {
        recevoir_deconnexion(
            self.verificateur.as_ref(),
            self.registre.as_ref(),
            logout_token,
        )
        .await
        .map_err(RefusJeton::from)
    }
}
