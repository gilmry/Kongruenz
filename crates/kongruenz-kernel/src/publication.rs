//! Publication ordonnée par flux : l'ajout à l'audit et la publication aux abonnés d'un même flux
//! se font sous un même verrou (arrêt B-8 de l'associé, ADR-004, ADR-011).
//!
//! Sans ce verrou, deux commandes concurrentes sur un flux peuvent ajouter `n` puis `n + 1` et
//! publier `n + 1` avant `n` : l'abonné reçoit un fait en avance. [`PublicationOrdonnee`] tient,
//! par flux, un verrou pris **avant** la lecture du flux et rendu **après** la publication : les
//! faits d'un flux partent donc dans l'ordre des versions.
//!
//! Portée : un processus. Entre plusieurs instances, l'ordre n'est garanti que par l'abonné
//! ([`crate::faits::AbonneLecteur`]), qui refuse un fait en avance puis rejoue son flux depuis
//! l'audit, dans l'ordre des versions (A-12).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use serde::Serialize;
use thiserror::Error;
use tokio::sync::Mutex as VerrouFlux;

use crate::audit::{Signataire, flux_de};
use crate::enveloppe::{Enveloppe, MessageId};
use crate::event_bus::EventBus;
use crate::event_store::StreamId;
use crate::faits::{ErreurAuditer, FaitAudite, MagasinAudit, auditer};
use crate::vocabulaire::Charge;

/// Échec de [`PublicationOrdonnee::auditer_et_publier`]. Ne porte aucune donnée du fait.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErreurPublication {
    /// Rien n'est ajouté ni publié.
    #[error(transparent)]
    Auditer(#[from] ErreurAuditer),
    /// Le fait est ajouté à l'audit mais le bus l'a refusé : les abonnés le retrouvent au rejeu.
    #[error("fait audité, publication refusée par le bus")]
    NonPublie,
}

/// Ajout à l'audit puis publication, sérialisés par flux.
pub struct PublicationOrdonnee {
    magasin: Arc<dyn MagasinAudit>,
    signataire: Arc<dyn Signataire>,
    bus: Arc<dyn EventBus>,
    verrous: Mutex<HashMap<StreamId, Arc<VerrouFlux<()>>>>,
}

impl std::fmt::Debug for PublicationOrdonnee {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PublicationOrdonnee")
            .field("flux_verrouilles", &self.flux_verrouilles())
            .finish_non_exhaustive()
    }
}

impl PublicationOrdonnee {
    /// Publie sur `bus` ce que `signataire` scelle et que `magasin` ajoute.
    #[must_use]
    pub fn new(
        magasin: Arc<dyn MagasinAudit>,
        signataire: Arc<dyn Signataire>,
        bus: Arc<dyn EventBus>,
    ) -> Self {
        Self {
            magasin,
            signataire,
            bus,
            verrous: Mutex::new(HashMap::new()),
        }
    }

    /// Nombre de flux dont un verrou est tenu ou attendu (les autres sont oubliés).
    #[must_use]
    pub fn flux_verrouilles(&self) -> usize {
        self.verrous
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    fn verrou(&self, flux: &StreamId) -> Arc<VerrouFlux<()>> {
        Arc::clone(
            self.verrous
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .entry(flux.clone())
                .or_default(),
        )
    }

    /// Oublie le verrou d'un flux que plus personne ne tient ni n'attend.
    fn liberer(&self, flux: &StreamId, verrou: Arc<VerrouFlux<()>>) {
        drop(verrou);
        let mut v = self.verrous.lock().unwrap_or_else(PoisonError::into_inner);
        if v.get(flux).is_some_and(|x| Arc::strong_count(x) == 1) {
            v.remove(flux);
        }
        drop(v);
    }

    /// Scelle, ajoute et publie le fait suivant de son flux, sous le verrou du flux.
    ///
    /// # Errors
    /// [`ErreurPublication::Auditer`] : rien n'est ajouté ni publié (version en conflit, message
    /// déjà traité, signataire ou magasin indisponible) ; [`ErreurPublication::NonPublie`] : le
    /// fait est audité mais le bus l'a refusé.
    pub async fn auditer_et_publier<C: Charge, R: Serialize + Sync>(
        &self,
        enveloppe: Enveloppe,
        charge: &C,
        commande: MessageId,
        resultat: &R,
    ) -> Result<FaitAudite, ErreurPublication> {
        let flux = flux_de(&enveloppe);
        let verrou = self.verrou(&flux);
        let garde = verrou.lock().await;
        let issue = match auditer(
            self.magasin.as_ref(),
            self.signataire.as_ref(),
            enveloppe,
            charge,
            commande,
            resultat,
        )
        .await
        {
            Ok(fait) => match self.bus.publish(fait.clone()).await {
                Ok(()) => Ok(fait),
                Err(_) => Err(ErreurPublication::NonPublie),
            },
            Err(e) => Err(e.into()),
        };
        drop(garde);
        self.liberer(&flux, verrou);
        issue
    }
}
