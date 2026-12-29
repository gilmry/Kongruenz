//! Ports du rôle d'associé que le noyau n'offre pas encore (attente-associe, B-2).
//!
//! L'architecture (§ 2) range `MagasinAudit` et `MessagesTraites` au noyau : ils arrivent avec les
//! stories 1.5 et 1.7. En les attendant, ce module déclare le port minimal dont les cas d'usage ont
//! besoin, [`JournalAudit`] : l'ajout d'une entrée et le marquage de la commande qui l'a causée se
//! font **ensemble** (une transaction en PostgreSQL), et la concurrence est optimiste (la version
//! ajoutée doit suivre la dernière du flux). Quand le noyau livrera ses ports, ce trait deviendra
//! un adaptateur vers eux.

use std::num::NonZeroU64;

use async_trait::async_trait;
use kongruenz_contrat as contrat;
use kongruenz_kernel::audit::EntreeAudit;
use kongruenz_kernel::enveloppe::MessageId;
use kongruenz_kernel::event_store::{Hash32, StreamId, Version};
use kongruenz_kernel::faits::MessageTraite;
use thiserror::Error;
use uuid::Uuid;

use crate::lecture::{flux_type_de, nom_flux};

/// Accusé d'une commande traitée : le fait qui en résulte (contrat : `Accuse`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accuse {
    /// Identifiant de la commande.
    pub message_id: MessageId,
    /// Identifiant du fait (le `message_id` de son enveloppe).
    pub fait_id: MessageId,
    /// Flux du fait.
    pub flux: StreamId,
    /// Version du fait dans son flux.
    pub version: Version,
    /// `hash_entree` de l'entrée d'audit du fait.
    pub hash_entree: Hash32,
    /// Vrai si la commande n'a pas produit ce fait-ci : message déjà traité, ou acte sans effet.
    pub doublon: bool,
}

impl Accuse {
    /// L'accusé du fait audité `entree`, causé par la commande `message_id`.
    #[must_use]
    pub fn de(message_id: MessageId, entree: &EntreeAudit, doublon: bool) -> Self {
        Self {
            message_id,
            fait_id: entree.enveloppe.message_id(),
            flux: entree.flux(),
            version: entree.version(),
            hash_entree: entree.hash_entree,
            doublon,
        }
    }
}

impl Accuse {
    /// L'accusé du contrat ; `None` si un champ sort de sa forme (flux hors du rôle d'associé).
    #[must_use]
    pub fn vers_contrat(&self) -> Option<contrat::Accuse> {
        Some(contrat::Accuse {
            message_id: contrat::IdUuid::try_from(self.message_id.0.to_string()).ok()?,
            fait_id: contrat::IdUuid::try_from(self.fait_id.0.to_string()).ok()?,
            flux_type: flux_type_de(&self.flux.aggregate_type)?,
            flux_id: contrat::IdUuid::try_from(self.flux.aggregate_id.to_string()).ok()?,
            version: NonZeroU64::new(self.version.0)?,
            hash_entree: contrat::Empreinte::try_from(self.hash_entree.to_string()).ok()?,
            doublon: self.doublon,
        })
    }

    /// L'accusé relu du contrat ; `None` si un champ sort de sa forme.
    #[must_use]
    pub fn du_contrat(a: &contrat::Accuse) -> Option<Self> {
        let id = |i: &contrat::IdUuid| Uuid::parse_str(i.as_str()).ok();
        Some(Self {
            message_id: MessageId(id(&a.message_id)?),
            fait_id: MessageId(id(&a.fait_id)?),
            flux: StreamId::new(nom_flux(a.flux_type), id(&a.flux_id)?),
            version: Version(a.version.get()),
            hash_entree: serde_json::to_value(&a.hash_entree)
                .and_then(serde_json::from_value)
                .ok()?,
            doublon: a.doublon,
        })
    }
}

/// Échec du journal. Ne porte aucune donnée de l'entrée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum ErreurJournal {
    /// La version ajoutée ne suit pas la dernière du flux : une autre écriture est passée avant.
    #[error("conflit de version")]
    ConflitDeVersion,
    /// La commande est déjà marquée traitée.
    #[error("commande déjà traitée")]
    DejaTraite,
    /// Le journal ne répond pas.
    #[error("journal indisponible")]
    Indisponible,
}

/// Un abonné aux faits audités (bus d'événements de la tranche, en attendant le `FaitAudite` du
/// noyau, story 1.5).
///
/// Un abonné reçoit un fait **après** son ajout au journal, et ne rend rien : il n'a aucun moyen
/// d'émettre une commande ni d'écrire au journal. Aucun signal ne devient donc un fait ADCON par
/// un abonné (FR-013, SEC-010).
#[async_trait]
pub trait AbonneFaits: Send + Sync {
    /// Reçoit le fait audité de séquence `sequence`.
    async fn recevoir(&self, sequence: u64, entree: &EntreeAudit);
}

/// Journal d'audit et registre des commandes traitées (ADR-011, FR-002).
#[async_trait]
pub trait JournalAudit: Send + Sync {
    /// Les entrées d'un flux, dans l'ordre des versions.
    async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurJournal>;

    /// Ce qui a été gardé d'une commande déjà traitée, tel quel : le cas d'usage le compare à la
    /// commande reçue (`kongruenz_kernel::idempotence`).
    async fn deja_traite(&self, commande: MessageId) -> Result<Option<Vec<u8>>, ErreurJournal>;

    /// Ajoute `entree` et marque `traite`, ensemble ; rend la séquence globale de
    /// l'entrée.
    ///
    /// # Errors
    /// [`ErreurJournal::ConflitDeVersion`] si la version de l'entrée ne suit pas la dernière du
    /// flux ; [`ErreurJournal::DejaTraite`] si la commande est déjà marquée. Dans les deux cas,
    /// rien n'est écrit.
    async fn ajouter(
        &self,
        entree: EntreeAudit,
        traite: MessageTraite,
    ) -> Result<u64, ErreurJournal>;

    /// Marque une commande traitée sans nouvelle entrée (acte sans effet).
    ///
    /// # Errors
    /// [`ErreurJournal::DejaTraite`] si la commande est déjà marquée.
    async fn marquer(&self, traite: MessageTraite) -> Result<(), ErreurJournal>;

    /// Au plus `limite` entrées de séquence strictement supérieure à `apres`, dans l'ordre.
    async fn lire(
        &self,
        apres: u64,
        limite: usize,
    ) -> Result<Vec<(u64, EntreeAudit)>, ErreurJournal>;
}
