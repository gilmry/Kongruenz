//! # kongruenz-event-bus-inmemory
//!
//! Implémentation synchrone et thread-safe de [`EventBus`] : route les
//! faits audités vers les subscribers selon leur type qualifié (`module.agregat.Nom`). Idéale en monolithe
//! et en tests. **Pas** prévue pour le scaling multi-process — utiliser
//! `kongruenz-event-bus-broker` pour cela.

use kongruenz_kernel::{
    event_bus::{EventBus, EventSubscriber},
    faits::FaitAudite,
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
    async fn publish(&self, fait: FaitAudite) -> KernelResult<()> {
        let subs: Vec<Arc<dyn EventSubscriber>> = {
            let guard = self.subscribers.read().await;
            guard
                .get(fait.type_nom().as_str())
                .map(|v| v.iter().map(Arc::clone).collect())
                .unwrap_or_default()
        };

        // Dispatch séquentiel : prévisible, idéal pour debug et tests.
        // Pour du parallélisme, utiliser le bus broker.
        for sub in subs {
            sub.handle(&fait).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    use kongruenz_kernel::audit::RaisonRupture;
    use kongruenz_kernel::audit::Signataire;
    use kongruenz_kernel::enveloppe::{
        ActeurId, Enveloppe, JetonId, MessageId, NatureActeur, NomType, Role, Segment, TraceId,
        TypeMessage, Vocabulaire,
    };
    use kongruenz_kernel::event_store::Version;
    use kongruenz_kernel::faits::{AbonneLecteur, Lecteur, RaisonRefus, auditer};
    use kongruenz_kernel::time::OccurredAt;
    use kongruenz_kernel::vocabulaire::Charge;
    use kongruenz_memoire::{MagasinAuditMemoire, SignataireLocal};
    use serde::{Deserialize, Serialize};
    use std::num::NonZeroU64;
    use std::sync::atomic::{AtomicU32, Ordering};
    use uuid::Uuid;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct ChoseArrivee {
        rang: u32,
    }

    impl Charge for ChoseArrivee {
        fn convient_a(&self, t: &TypeMessage) -> bool {
            t.nom_qualifie() == "essai.chose.ChoseArrivee"
        }
    }

    struct Compteur {
        count: AtomicU32,
    }

    #[async_trait]
    impl EventSubscriber for Compteur {
        fn subscribed_to(&self) -> &[&'static str] {
            &["essai.chose.ChoseArrivee"]
        }

        async fn handle(&self, _fait: &FaitAudite) -> KernelResult<()> {
            self.count.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    fn enveloppe(nom: &str, agregat: Uuid, v: u64) -> Enveloppe {
        Enveloppe::constructeur()
            .message_id(MessageId::new())
            .type_message(TypeMessage::new(
                Segment::try_from("essai").unwrap(),
                Segment::try_from("chose").unwrap(),
                NomType::try_from(nom).unwrap(),
                NonZeroU64::MIN,
            ))
            .vocabulaire(Vocabulaire::AdconEvenement)
            .survenu_le(OccurredAt(
                Utc.with_ymd_and_hms(2026, 12, 12, 10, 0, 0).unwrap(),
            ))
            .agregat_id(agregat)
            .agregat_version(Version(v))
            .acteur(ActeurId::try_from("sujet-fictif-1").unwrap())
            .nature_acteur(NatureActeur::Personne)
            .role(Role::try_from("associe").unwrap())
            .jeton_id(JetonId::try_from("jti-fictif-1").unwrap())
            .trace_id(TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736").unwrap())
            .cause(MessageId(Uuid::from_u128(1)))
            .construire()
            .unwrap()
    }

    async fn fait(
        m: &MagasinAuditMemoire,
        s: &dyn Signataire,
        nom: &str,
        agregat: Uuid,
        v: u64,
    ) -> FaitAudite {
        auditer(
            m,
            s,
            enveloppe(nom, agregat, v),
            &ChoseArrivee {
                rang: u32::try_from(v).unwrap(),
            },
            MessageId::new(),
            &v,
        )
        .await
        .unwrap()
    }

    #[tokio::test]
    async fn publish_dispatches_to_matching_subscribers() {
        let bus = InMemoryEventBus::new();
        let counter = Arc::new(Compteur {
            count: AtomicU32::new(0),
        });
        bus.subscribe(Arc::clone(&counter) as Arc<dyn EventSubscriber>)
            .await;
        let m = MagasinAuditMemoire::new();
        let s = SignataireLocal::new("essai").unwrap();
        let f = fait(&m, &s, "ChoseArrivee", Uuid::now_v7(), 1).await;
        bus.publish(f.clone()).await.unwrap();
        bus.publish(f).await.unwrap();
        assert_eq!(counter.count.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn publish_ignores_unmatched_event_type() {
        let bus = InMemoryEventBus::new();
        let counter = Arc::new(Compteur {
            count: AtomicU32::new(0),
        });
        bus.subscribe(Arc::clone(&counter) as Arc<dyn EventSubscriber>)
            .await;
        let m = MagasinAuditMemoire::new();
        let s = SignataireLocal::new("essai").unwrap();
        let f = fait(&m, &s, "AutreArrivee", Uuid::now_v7(), 1).await;
        bus.publish(f).await.unwrap();
        assert_eq!(counter.count.load(Ordering::SeqCst), 0);
    }

    struct Rangs;

    impl Lecteur for Rangs {
        type Etat = Vec<u32>;
        const TYPES: &'static [&'static str] = &["essai.chose.ChoseArrivee"];
        fn appliquer(etat: &mut Vec<u32>, fait: &FaitAudite) {
            etat.push(fait.charge::<ChoseArrivee>().unwrap().rang);
        }
    }

    // @happy et @security (DoD 2, DoD 5) — du magasin au lecteur par le bus : un fait audité et
    // signé est appliqué ; le même fait vérifié contre un autre trousseau est refusé et compté.
    #[tokio::test]
    async fn de_l_audit_au_lecteur() {
        let m = Arc::new(MagasinAuditMemoire::new());
        let s = SignataireLocal::new("essai").unwrap();
        let autre = SignataireLocal::new("essai").unwrap();
        let bus = InMemoryEventBus::new();
        let lecteur = Arc::new(AbonneLecteur::<Rangs>::new(s.trousseau(), m.clone()));
        let mefiant = Arc::new(AbonneLecteur::<Rangs>::new(autre.trousseau(), m.clone()));
        bus.subscribe(lecteur.clone()).await;
        bus.subscribe(mefiant.clone()).await;
        let agregat = Uuid::now_v7();
        for v in 1..=2 {
            let f = fait(&m, &s, "ChoseArrivee", agregat, v).await;
            bus.publish(f).await.unwrap();
        }
        assert_eq!(lecteur.lire(Clone::clone), vec![1, 2]);
        assert!(mefiant.lire(Vec::is_empty));
        assert_eq!(
            mefiant.refus(RaisonRefus::Rupture(RaisonRupture::Signature)),
            2
        );
    }
}
