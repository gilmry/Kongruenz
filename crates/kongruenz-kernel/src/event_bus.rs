//! Domain Events, enveloppe, et trait [`EventBus`].
//!
//! Le kernel **ne définit pas** d'événements métier — chaque bounded context
//! a les siens. Le kernel définit le **contrat** : un `DomainEvent`
//! sérialisable, encapsulé dans une [`EventEnvelope`] qui transporte les
//! métadonnées universelles (id, horodatage, version, agrégat source).

use crate::faits::FaitAudite;
use crate::ids::EventId;
use crate::result::KernelResult;
use crate::time::OccurredAt;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Tout événement métier (Domain Event ou Application Event) implémente ce
/// trait. La sérialisation passe par `serde_json` (format pivot polyglotte
/// pour interop monolithe ↔ microservices).
pub trait DomainEvent: Serialize + for<'de> Deserialize<'de> + Send + Sync + 'static {
    /// Nom canonique de l'événement (utilisé pour le routage du bus).
    ///
    /// Format conseillé : `<module>.<aggregate>.<EventName>`,
    /// ex. `"koprogo.meeting.MeetingCreated"`.
    fn event_type(&self) -> &'static str;
}

/// Enveloppe transportant un événement avec ses métadonnées.
///
/// Format de la charge utile : `serde_json::Value` (format pivot).
/// Permet aux subscribers de désérialiser **uniquement** les événements
/// qu'ils savent traiter, sans coupler le kernel aux types métier.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub event_id: EventId,
    pub event_type: String,
    pub aggregate_id: Uuid,
    pub aggregate_type: String,
    pub version: u64,
    pub occurred_at: OccurredAt,
    pub payload: serde_json::Value,
}

impl EventEnvelope {
    pub fn from_event<E: DomainEvent>(
        event: &E,
        aggregate_id: Uuid,
        aggregate_type: impl Into<String>,
        version: u64,
        occurred_at: OccurredAt,
    ) -> KernelResult<Self> {
        Ok(Self {
            event_id: EventId::new(),
            event_type: event.event_type().to_owned(),
            aggregate_id,
            aggregate_type: aggregate_type.into(),
            version,
            occurred_at,
            payload: serde_json::to_value(event)?,
        })
    }

    pub fn decode<E: DomainEvent>(&self) -> KernelResult<E> {
        Ok(serde_json::from_value(self.payload.clone())?)
    }
}

/// Subscriber : abonné à un type de fait.
///
/// Il reçoit un [`FaitAudite`] (v0.2, I-1) : jamais un fait brut, et il le revérifie avant de
/// l'appliquer (voir [`crate::faits::AbonneLecteur`]). Erreurs : le bus décide de la stratégie
/// (retry, dead-letter, log) selon l'impl.
#[async_trait]
pub trait EventSubscriber: Send + Sync {
    /// Liste des types consommés (noms qualifiés `module.agregat.Nom`).
    fn subscribed_to(&self) -> &[&'static str];

    /// Gère un fait reçu.
    async fn handle(&self, fait: &FaitAudite) -> KernelResult<()>;
}

/// Bus de publication des faits audités.
///
/// Deux implémentations canoniques :
/// - `kongruenz-event-bus-inmemory` (mono) — synchrone, idéal en tests et
///   en monolithe.
/// - `kongruenz-event-bus-broker` (micro) — asynchrone via NATS/RabbitMQ/Redis.
#[async_trait]
pub trait EventBus: Send + Sync {
    /// Publie un fait audité ; le bus le route vers les abonnés de son type.
    async fn publish(&self, fait: FaitAudite) -> KernelResult<()>;
}
