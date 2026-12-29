//! CQRS — chemin **écriture** (Commands), idempotent par `message_id` (FR-002).
//!
//! Ce contrat ne dit rien de l'**origine** du message (SEC-011) : il ne compare ni la personne ni la
//! demande. Tant que la story TE-E14 n'est pas faite, les cas d'usage passent par
//! [`crate::idempotence`], pas par ce bus.

use async_trait::async_trait;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::enveloppe::Enveloppe;
use crate::faits::ErreurMagasin;

/// Marker d'une `Command`.
///
/// Une commande exprime une **intention de changement** (`CreateMeeting`,
/// `RegisterVote`). Toujours nommée à l'impératif. Toujours sérialisable
/// pour autoriser un routage par broker en mode micro.
///
/// Son résultat est sérialisable : un message déjà traité renvoie le résultat gardé, relu, sans
/// nouvel effet, **à qui que ce soit et pour quelque commande que ce soit** (TE-E14). Son erreur est typée et sait porter les erreurs du bus.
pub trait Command: Serialize + for<'de> Deserialize<'de> + Send + Sync + 'static {
    /// Résultat de la commande, mémorisé avec son `message_id`.
    type Output: Serialize + DeserializeOwned + Send + Sync + 'static;
    /// Erreur typée du gestionnaire (ADR-005).
    type Erreur: From<ErreurBus> + Send + 'static;

    /// Nom canonique de la commande (routage, journaux).
    fn command_type(&self) -> &'static str;
}

/// Erreur du bus lui-même, distincte des refus du gestionnaire.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErreurBus {
    /// Aucun gestionnaire enregistré pour ce type de commande.
    #[error("aucun gestionnaire pour {0}")]
    SansGestionnaire(&'static str),
    /// Résultat mémorisé illisible, ou résultat non sérialisable.
    #[error("résultat mémorisé illisible")]
    Resultat,
    /// La mémoire des messages traités n'a pas répondu.
    #[error(transparent)]
    Traites(#[from] ErreurMagasin),
}

/// Gestionnaire d'une commande : il reçoit l'enveloppe (acteur, `jti`, `message_id`, cause).
#[async_trait]
pub trait CommandHandler<C: Command>: Send + Sync {
    /// Traite la commande.
    ///
    /// # Errors
    /// L'erreur typée de la commande.
    async fn handle(&self, enveloppe: &Enveloppe, command: C) -> Result<C::Output, C::Erreur>;
}

/// Bus de commandes : route vers le gestionnaire du type, une seule fois par `message_id`.
#[async_trait]
pub trait CommandBus: Send + Sync {
    /// Envoie une commande. Un `message_id` déjà traité, ou en cours, rend le résultat du premier
    /// envoi sans nouvel effet, sans vérifier que la personne et la demande sont les mêmes (TE-E14) ; une erreur n'est pas mémorisée (le message peut être rejoué).
    ///
    /// # Errors
    /// [`ErreurBus`] converti, ou l'erreur du gestionnaire.
    async fn dispatch<C: Command>(
        &self,
        enveloppe: Enveloppe,
        command: C,
    ) -> Result<C::Output, C::Erreur>;
}
