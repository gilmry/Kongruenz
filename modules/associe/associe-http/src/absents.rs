//! Ports absents, qui refusent tout.
//!
//! Le binaire de la tranche les branche tant que les adaptateurs réels ne sont pas livrés
//! (vérification RS256 du lot 4, signataire OpenBao, habilitations en base ; stories 1.7 à 1.10,
//! attente-associe B-2 et B-9).
//!
//! Chacun refuse, et refuse fermé : aucun jeton n'est accepté, aucune signature n'est rendue,
//! aucune habilitation n'est lue, et `/pret` répond 503. Le binaire sert ainsi le contrat sans
//! jamais agir, plutôt que d'agir avec une clé ou des droits de démonstration.

use associe_application::Emetteur;
use async_trait::async_trait;
use kongruenz_kernel::audit::{CleId, ErreurSignataire, Signataire, SignatureEntree};
use kongruenz_kernel::enveloppe::JetonId;
use kongruenz_kernel::event_store::Hash32;
use kongruenz_kernel::habilitation::{ErreurHabilitation, Habilitation, Habilitations};
use kongruenz_kernel::revocation::{self, Deconnexion, ErreurRevocation};

use crate::{RefusJeton, Revocations, Sonde, VerificateurJeton};

/// Aucun vérificateur : tout jeton est `jeton_invalide`.
#[derive(Debug, Default, Clone, Copy)]
pub struct JetonsAbsents;

#[async_trait]
impl VerificateurJeton for JetonsAbsents {
    async fn verifier(&self, _jeton: &str) -> Result<Emetteur, RefusJeton> {
        Err(RefusJeton::Invalide)
    }
}

/// Aucun registre d'habilitations : indisponible.
#[derive(Debug, Default, Clone, Copy)]
pub struct HabilitationsAbsentes;

#[async_trait]
impl Habilitations for HabilitationsAbsentes {
    async fn deposer(&self, _jti: JetonId, _h: Habilitation) -> Result<(), ErreurHabilitation> {
        Err(ErreurHabilitation::Indisponible)
    }

    async fn lire(&self, _jti: &JetonId) -> Result<Option<Habilitation>, ErreurHabilitation> {
        Err(ErreurHabilitation::Indisponible)
    }
}

/// Aucun signataire : indisponible.
#[derive(Debug, Clone)]
pub struct SignataireAbsent {
    cle: CleId,
}

impl SignataireAbsent {
    /// Un signataire absent, sous le nom de clé `cle`.
    #[must_use]
    pub const fn new(cle: CleId) -> Self {
        Self { cle }
    }
}

#[async_trait]
impl Signataire for SignataireAbsent {
    async fn signer(&self, _h: &Hash32) -> Result<SignatureEntree, ErreurSignataire> {
        Err(ErreurSignataire::Indisponible)
    }

    fn cle_courante(&self) -> CleId {
        self.cle.clone()
    }
}

/// Une dépendance manque : `/pret` répond 503.
#[derive(Debug, Default, Clone, Copy)]
pub struct NonPret;

#[async_trait]
impl Sonde for NonPret {
    async fn pret(&self) -> bool {
        false
    }
}

/// Aucun port de révocation : tout `logout_token` est `jeton_invalide`, rien n'est inscrit.
///
/// Côté noyau, le registre est indisponible, donc aucune commande n'est acceptée (A-14 : une
/// panne des révocations n'est jamais un accord).
#[derive(Debug, Default, Clone, Copy)]
pub struct RevocationsAbsentes;

#[async_trait]
impl Revocations for RevocationsAbsentes {
    async fn inscrire(&self, _logout_token: &str) -> Result<(), RefusJeton> {
        Err(RefusJeton::Invalide)
    }
}

#[async_trait]
impl revocation::Revocations for RevocationsAbsentes {
    async fn revoquer(&self, _deconnexion: Deconnexion) -> Result<(), ErreurRevocation> {
        Err(ErreurRevocation::Indisponible)
    }

    async fn est_revoque(&self, _h: &Habilitation) -> Result<bool, ErreurRevocation> {
        Err(ErreurRevocation::Indisponible)
    }
}
