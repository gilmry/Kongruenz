//! CQRS — chemin **écriture** (Commands).

use crate::result::KernelResult;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// Marker d'une `Command`.
///
/// Une commande exprime une **intention de changement** (`CreateMeeting`,
/// `RegisterVote`). Toujours nommée à l'impératif. Toujours sérialisable
/// pour autoriser un routage par broker en mode micro.
pub trait Command: Serialize + for<'de> Deserialize<'de> + Send + Sync + 'static {
    /// Type associé : retour utile du handler (souvent `()` ou un id créé).
    type Output: Send + 'static;

    /// Nom canonique de la commande (`<module>.<Verb><Aggregate>`).
    fn command_type(&self) -> &'static str;
}

/// Handler d'une commande spécifique.
///
/// L'`Application Service` se traduit le plus souvent en un
/// `CommandHandler` qui : charge les agrégats via les ports, exécute la
/// logique métier, persiste, publie les Application Events.
#[async_trait]
pub trait CommandHandler<C: Command>: Send + Sync {
    async fn handle(&self, command: C) -> KernelResult<C::Output>;
}

/// Bus de commandes.
///
/// L'implémentation concrète résout le handler à partir du `command_type`.
/// Le contrat reste générique : route, exécute, retourne.
#[async_trait]
pub trait CommandBus: Send + Sync {
    async fn dispatch<C: Command>(&self, command: C) -> KernelResult<C::Output>;
}
