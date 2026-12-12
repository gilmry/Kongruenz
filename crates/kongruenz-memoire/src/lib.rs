//! Adaptateurs en mémoire du noyau Kongruenz, pour le développement et les tests.
//!
//! - [`SignataireLocal`] : port [`Signataire`] d'ADR-011 sur une clé Ed25519 tirée de
//!   `/dev/urandom` au démarrage. La clé ne quitte jamais la mémoire du processus : elle n'est ni
//!   écrite, ni journalisée, ni montrée par `Debug`. Dans le cluster, OpenBao transit la remplace
//!   derrière le même port (story 1.9).
//! - [`HabilitationsMemoire`] : port `Habilitations` d'ADR-012, borné par l'expiration.
//! - [`RevocationsMemoire`] : port `Revocations` (story 1.10), borné par la durée de vie maximale
//!   des jetons.
//! - [`MagasinAuditMemoire`] : magasin d'audit, ajout seul, entrée et message traité ensemble.
//! - [`VerificateurFictif`] : port `VerificateurJeton`, table de jetons fictifs (tests).
//! - [`BusCommandesMemoire`] : bus de commandes idempotent par `message_id` (FR-002).
//! - [`RegistreClesMemoire`] et [`DepotAncreMemoire`] : registre des clés publiques en ajout seul
//!   et dépôt d'ancres de zone 3 (la vérification ne dépend pas du signataire en ligne).

mod bus_commandes;
mod cles;
#[cfg(test)]
mod essai;
mod habilitations;
mod magasin;
mod publication;
mod revocations;
mod verificateur;
pub use bus_commandes::BusCommandesMemoire;
pub use cles::{DepotAncreMemoire, RegistreClesMemoire};
pub use habilitations::HabilitationsMemoire;
pub use magasin::MagasinAuditMemoire;
pub use revocations::RevocationsMemoire;
pub use verificateur::VerificateurFictif;

use std::io::Read;
use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;
use ed25519_dalek::{Signer, SigningKey};
use kongruenz_kernel::audit::{CleId, ErreurSignataire, Signataire, SignatureEntree, Trousseau};
use kongruenz_kernel::event_store::Hash32;
use thiserror::Error;

/// Le signataire local n'a pas pu naître.
#[derive(Debug, Error)]
pub enum ErreurSignataireLocal {
    #[error("source d'aléa indisponible")]
    Alea(#[from] std::io::Error),
    #[error("préfixe d'identifiant de clé hors forme")]
    PrefixeHorsForme,
    #[error("clé publique refusée par le trousseau")]
    ClePublique,
}

struct CleCourante {
    rang: u32,
    cle: SigningKey,
}

/// Signataire Ed25519 local, à clé éphémère et rotation (développement, tests).
pub struct SignataireLocal {
    prefixe: String,
    courante: Mutex<CleCourante>,
    /// Clés publiques de toutes les clés tenues, dans l'ordre de rotation.
    publiques: Mutex<Trousseau>,
}

impl std::fmt::Debug for SignataireLocal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignataireLocal")
            .field("cle_courante", &self.cle_courante())
            .finish_non_exhaustive()
    }
}

fn tirer() -> Result<SigningKey, ErreurSignataireLocal> {
    let mut graine = [0u8; 32];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut graine)?;
    let cle = SigningKey::from_bytes(&graine);
    graine.fill(0);
    Ok(cle)
}

fn id(prefixe: &str, rang: u32) -> CleId {
    // Le préfixe est contrôlé à la naissance : l'identifiant est toujours dans sa forme.
    CleId::try_from(format!("{prefixe}-{rang}")).unwrap_or_else(|_| unreachable!())
}

impl SignataireLocal {
    /// Un signataire local, préfixe d'identifiant `prefixe` (ex. `local-dev`).
    ///
    /// # Errors
    /// Préfixe hors forme (refusé par [`CleId`]) ou source d'aléa indisponible.
    pub fn new(prefixe: &str) -> Result<Self, ErreurSignataireLocal> {
        CleId::try_from(format!("{prefixe}-1"))
            .map_err(|_| ErreurSignataireLocal::PrefixeHorsForme)?;
        let cle = tirer()?;
        let mut publiques = Trousseau::new();
        publiques
            .ajouter(id(prefixe, 1), cle.verifying_key().as_bytes())
            .map_err(|_| ErreurSignataireLocal::ClePublique)?;
        Ok(Self {
            prefixe: prefixe.to_owned(),
            courante: Mutex::new(CleCourante { rang: 1, cle }),
            publiques: Mutex::new(publiques),
        })
    }

    /// Tourne la clé : la nouvelle signe, l'ancienne reste au trousseau pour vérifier.
    ///
    /// # Errors
    /// Source d'aléa indisponible.
    pub fn tourner(&self) -> Result<CleId, ErreurSignataireLocal> {
        let cle = tirer()?;
        let mut c = self.courante.lock().unwrap_or_else(PoisonError::into_inner);
        let rang = c.rang + 1;
        let nouvel_id = id(&self.prefixe, rang);
        let publique = cle.verifying_key();
        *c = CleCourante { rang, cle };
        drop(c);
        self.publiques
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .ajouter(nouvel_id.clone(), publique.as_bytes())
            .map_err(|_| ErreurSignataireLocal::ClePublique)?;
        Ok(nouvel_id)
    }

    /// Le trousseau des clés publiques tenues (à donner au vérificateur).
    #[must_use]
    pub fn trousseau(&self) -> Trousseau {
        self.publiques
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

#[async_trait]
impl Signataire for SignataireLocal {
    async fn signer(&self, hash_entree: &Hash32) -> Result<SignatureEntree, ErreurSignataire> {
        let c = self.courante.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(SignatureEntree {
            cle_id: id(&self.prefixe, c.rang),
            octets: c.cle.sign(&hash_entree.0).to_bytes().to_vec(),
        })
    }

    fn cle_courante(&self) -> CleId {
        let c = self.courante.lock().unwrap_or_else(PoisonError::into_inner);
        id(&self.prefixe, c.rang)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // @happy — la signature locale se vérifie par le trousseau du noyau.
    #[tokio::test]
    async fn signe_et_se_verifie() {
        let s = SignataireLocal::new("local-dev").unwrap();
        let h = Hash32([3; 32]);
        let sig = s.signer(&h).await.unwrap();
        assert_eq!(sig.cle_id.as_str(), "local-dev-1");
        assert_eq!(s.trousseau().verifier(&h, &sig), Ok(()));
    }

    // @edge — rotation : nouvelle clé courante, l'ancienne vérifie encore.
    #[tokio::test]
    async fn rotation() {
        let s = SignataireLocal::new("local-dev").unwrap();
        let h = Hash32([4; 32]);
        let avant = s.signer(&h).await.unwrap();
        let nouvel = s.tourner().unwrap();
        let apres = s.signer(&h).await.unwrap();
        assert_eq!(apres.cle_id, nouvel);
        assert_ne!(avant.octets, apres.octets);
        let t = s.trousseau();
        assert_eq!(t.len(), 2);
        assert_eq!(t.verifier(&h, &avant), Ok(()));
        assert_eq!(t.verifier(&h, &apres), Ok(()));
    }

    // @security — deux signataires ne partagent pas de clé (aucune graine constante) ;
    // `Debug` ne montre que l'identifiant de clé.
    #[tokio::test]
    async fn cles_tirees_et_debug_sans_cle() {
        let a = SignataireLocal::new("local-dev").unwrap();
        let b = SignataireLocal::new("local-dev").unwrap();
        let h = Hash32([5; 32]);
        let sa = a.signer(&h).await.unwrap();
        assert!(b.trousseau().verifier(&h, &sa).is_err());
        let d = format!("{a:?}");
        let cle = a.courante.lock().unwrap().cle.to_bytes();
        let montree = format!("{cle:?}");
        assert!(d.contains("local-dev-1"));
        assert!(!d.contains(&montree));
        assert!(!d.contains("SigningKey"));
        assert!(matches!(
            SignataireLocal::new("préfixe invalide"),
            Err(ErreurSignataireLocal::PrefixeHorsForme)
        ));
    }
}
