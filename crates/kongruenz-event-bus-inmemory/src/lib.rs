//! # kongruenz-event-bus-inmemory
//!
//! Implémentation synchrone et thread-safe de [`EventBus`] : route les
//! enveloppes vers les subscribers selon `event_type`. Idéale en monolithe
//! et en tests. **Pas** prévue pour le scaling multi-process — utiliser
//! `kongruenz-event-bus-broker` pour cela.

use kongruenz_kernel::{
    event_bus::{EventBus, EventEnvelope, EventSubscriber},
    result::KernelResult,
};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use async_trait::async_trait;

#[derive(Default)]
pub struct InMemoryEventBus {
    /// Map `event_type` → liste de subscribers concernés.
    subscribers: RwLock<HashMap<&'static str, Vec<Arc<dyn EventSubscriber>>>>,
}

impl InMemoryEventBus {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Enregistre un subscriber pour tous les `event_type` qu'il déclare.
    pub async fn subscribe(&self, subscriber: Arc<dyn EventSubscriber>) {
        let mut guard = self.subscribers.write().await;
        for event_type in subscriber.subscribed_to() {
            guard
                .entry(*event_type)
                .or_default()
                .push(Arc::clone(&subscriber));
        }
    }
}

#[async_trait]
impl EventBus for InMemoryEventBus {
    async fn publish(&self, envelope: EventEnvelope) -> KernelResult<()> {
        let subs: Vec<Arc<dyn EventSubscriber>> = {
            let guard = self.subscribers.read().await;
            guard
                .get(envelope.event_type.as_str())
                .map(|v| v.iter().map(Arc::clone).collect())
                .unwrap_or_default()
        };

        // Dispatch séquentiel : prévisible, idéal pour debug et tests.
        // Pour du parallélisme, utiliser le bus broker.
        for sub in subs {
            sub.handle(envelope.clone()).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use chrono::Utc;
    use kongruenz_kernel::{
        event_bus::DomainEvent,
        ids::EventId,
        time::OccurredAt,
    };
    use serde::{Deserialize, Serialize};
    use std::sync::atomic::{AtomicU32, Ordering};
    use uuid::Uuid;

    #[derive(Debug, Serialize, Deserialize)]
    struct ThingHappened {
        what: String,
    }

    impl DomainEvent for ThingHappened {
        fn event_type(&self) -> &'static str {
            "test.thing.ThingHappened"
        }
    }

    struct Counter {
        count: AtomicU32,
    }

    #[async_trait]
    impl EventSubscriber for Counter {
        fn subscribed_to(&self) -> &[&'static str] {
            &["test.thing.ThingHappened"]
        }

        async fn handle(&self, _envelope: EventEnvelope) -> KernelResult<()> {
            self.count.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    #[tokio::test]
    async fn publish_dispatches_to_matching_subscribers() {
        let bus = InMemoryEventBus::new();
        let counter = Arc::new(Counter {
            count: AtomicU32::new(0),
        });
        bus.subscribe(Arc::clone(&counter) as Arc<dyn EventSubscriber>)
            .await;

        let event = ThingHappened {
            what: "hello".into(),
        };
        let envelope = EventEnvelope {
            event_id: EventId::new(),
            event_type: event.event_type().to_owned(),
            aggregate_id: Uuid::now_v7(),
            aggregate_type: "test.thing".into(),
            version: 1,
            occurred_at: OccurredAt::from_datetime(Utc::now()),
            payload: serde_json::to_value(&event).unwrap(),
        };

        bus.publish(envelope.clone()).await.unwrap();
        bus.publish(envelope).await.unwrap();

        assert_eq!(counter.count.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn publish_ignores_unmatched_event_type() {
        let bus = InMemoryEventBus::new();
        let counter = Arc::new(Counter {
            count: AtomicU32::new(0),
        });
        bus.subscribe(Arc::clone(&counter) as Arc<dyn EventSubscriber>)
            .await;

        let envelope = EventEnvelope {
            event_id: EventId::new(),
            event_type: "test.other.OtherHappened".into(),
            aggregate_id: Uuid::now_v7(),
            aggregate_type: "test.other".into(),
            version: 1,
            occurred_at: OccurredAt::from_datetime(Utc::now()),
            payload: serde_json::json!({}),
        };

        bus.publish(envelope).await.unwrap();
        assert_eq!(counter.count.load(Ordering::SeqCst), 0);
    }
}
