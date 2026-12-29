//! Bus de commandes en mémoire, écrit comme s'il voyageait (FR-002).
//!
//! Un `message_id` n'est traité qu'une fois : les envois concurrents du même message attendent
//! le premier et reçoivent son résultat ; un message déjà traité (mémoire du processus, ou
//! [`MessagesTraites`] qui survit au processus) rend le même résultat sans nouvel effet. Une
//! erreur n'est pas mémorisée : le message peut être rejoué.
//!
//! **À ne pas employer avant la story TE-E14** : ce bus ne compare pas l'origine du message (SEC-011).
//! Qui reprend le `message_id` d'autrui, ou l'emploie pour une autre commande, reçoit le résultat
//! d'origine, comme si sa demande avait été traitée. Aucun OS ne l'emploie à ce jour ; les trois
//! passent par `kongruenz_kernel::idempotence`.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, RwLock};

use async_trait::async_trait;
use kongruenz_kernel::command_bus::{Command, CommandBus, CommandHandler, ErreurBus};
use kongruenz_kernel::enveloppe::{Enveloppe, MessageId};
use kongruenz_kernel::faits::MessagesTraites;
use tokio::sync::OnceCell;

type Gestionnaire = Arc<dyn Any + Send + Sync>;

/// Bus de commandes en mémoire, idempotent par `message_id` seul : l'origine n'est pas comparée, ne
/// pas l'employer avant TE-E14 (voir le module).
pub struct BusCommandesMemoire {
    gestionnaires: RwLock<HashMap<TypeId, Gestionnaire>>,
    en_cours: Mutex<HashMap<MessageId, Arc<OnceCell<Vec<u8>>>>>,
    traites: Arc<dyn MessagesTraites>,
}

impl BusCommandesMemoire {
    /// Un bus sans gestionnaire, qui consulte `traites` avant tout traitement.
    #[must_use]
    #[deprecated(
        note = "ne compare pas l'origine d'un message (SEC-011) : à ne pas employer avant TE-E14"
    )]
    pub fn new(traites: Arc<dyn MessagesTraites>) -> Self {
        Self {
            gestionnaires: RwLock::new(HashMap::new()),
            en_cours: Mutex::new(HashMap::new()),
            traites,
        }
    }

    /// Enregistre le gestionnaire de `C` (le dernier enregistré l'emporte).
    pub fn enregistrer<C: Command>(&self, gestionnaire: Arc<dyn CommandHandler<C>>) {
        let g: Gestionnaire = Arc::new(gestionnaire);
        self.gestionnaires
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(TypeId::of::<C>(), g);
    }

    fn gestionnaire<C: Command>(&self) -> Option<Arc<dyn CommandHandler<C>>> {
        self.gestionnaires
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&TypeId::of::<C>())
            .and_then(|g| (**g).downcast_ref::<Arc<dyn CommandHandler<C>>>())
            .cloned()
    }

    /// La garde du message : une seule cellule par `message_id`, tenue pendant tout le
    /// traitement.
    fn garde(&self, id: MessageId) -> Arc<OnceCell<Vec<u8>>> {
        Arc::clone(
            self.en_cours
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .entry(id)
                .or_default(),
        )
    }
}

impl std::fmt::Debug for BusCommandesMemoire {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BusCommandesMemoire")
            .finish_non_exhaustive()
    }
}

#[async_trait]
impl CommandBus for BusCommandesMemoire {
    async fn dispatch<C: Command>(
        &self,
        enveloppe: Enveloppe,
        command: C,
    ) -> Result<C::Output, C::Erreur> {
        let Some(gestionnaire) = self.gestionnaire::<C>() else {
            return Err(ErreurBus::SansGestionnaire(command.command_type()).into());
        };
        let id = enveloppe.message_id();
        let cellule = self.garde(id);
        let mut neuf: Option<C::Output> = None;
        let place = &mut neuf;
        let traites = &self.traites;
        let octets = cellule
            .get_or_try_init(|| async move {
                if let Some(r) = traites
                    .deja_traite(id)
                    .await
                    .map_err(|e| C::Erreur::from(ErreurBus::from(e)))?
                {
                    return Ok::<Vec<u8>, C::Erreur>(r);
                }
                let sortie = gestionnaire.handle(&enveloppe, command).await?;
                let o = serde_json::to_vec(&sortie)
                    .map_err(|_| C::Erreur::from(ErreurBus::Resultat))?;
                *place = Some(sortie);
                Ok::<Vec<u8>, C::Erreur>(o)
            })
            .await?;
        // Premier traitement : le résultat tel quel ; doublon : le résultat mémorisé, relu.
        neuf.map_or_else(
            || serde_json::from_slice(octets).map_err(|_| ErreurBus::Resultat.into()),
            Ok,
        )
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        deprecated,
        reason = "le bus se teste ; son premier usage ailleurs rougit (TE-E14)"
    )]
    use std::num::NonZeroU64;
    use std::sync::atomic::{AtomicU32, Ordering};

    use chrono::{TimeZone, Utc};
    use kongruenz_kernel::audit::Signataire;
    use kongruenz_kernel::enveloppe::{
        ActeurId, JetonId, NatureActeur, NomType, Role, Segment, TraceId, TypeMessage, Vocabulaire,
    };
    use kongruenz_kernel::event_store::Version;
    use kongruenz_kernel::faits::{LectureAudit, auditer};
    use kongruenz_kernel::time::OccurredAt;
    use kongruenz_kernel::vocabulaire::Charge;
    use serde::{Deserialize, Serialize};
    use tokio::task::JoinSet;
    use uuid::Uuid;

    use super::*;
    use crate::{MagasinAuditMemoire, SignataireLocal};

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    struct Consentir {
        objet: Uuid,
    }

    #[derive(Debug, PartialEq, Eq, thiserror::Error)]
    enum ErreurConsentir {
        #[error(transparent)]
        Bus(#[from] ErreurBus),
        #[error("refusé")]
        Refuse,
    }

    impl Command for Consentir {
        type Output = u32;
        type Erreur = ErreurConsentir;
        fn command_type(&self) -> &'static str {
            "associe.rfc.Consentir"
        }
    }

    /// Gestionnaire d'essai : compte ses effets, cède la main au milieu (lecture puis effet).
    #[derive(Default)]
    struct Compteur {
        effets: AtomicU32,
        refuser: bool,
    }

    #[async_trait]
    impl CommandHandler<Consentir> for Compteur {
        async fn handle(&self, _e: &Enveloppe, _c: Consentir) -> Result<u32, ErreurConsentir> {
            tokio::task::yield_now().await;
            if self.refuser {
                return Err(ErreurConsentir::Refuse);
            }
            Ok(self.effets.fetch_add(1, Ordering::SeqCst) + 1)
        }
    }

    fn type_message(nom: &str) -> TypeMessage {
        TypeMessage::new(
            Segment::try_from("associe").unwrap(),
            Segment::try_from("rfc").unwrap(),
            NomType::try_from(nom).unwrap(),
            NonZeroU64::MIN,
        )
    }

    fn enveloppe(id: MessageId, nom: &str, voc: Vocabulaire, agregat: Uuid, v: u64) -> Enveloppe {
        let c = Enveloppe::constructeur()
            .message_id(id)
            .type_message(type_message(nom))
            .vocabulaire(voc)
            .survenu_le(OccurredAt(
                Utc.with_ymd_and_hms(2026, 12, 12, 10, 0, 0).unwrap(),
            ))
            .agregat_id(agregat)
            .agregat_version(Version(v))
            .acteur(ActeurId::try_from("sujet-fictif-1").unwrap())
            .nature_acteur(NatureActeur::Personne)
            .role(Role::try_from("associe").unwrap())
            .jeton_id(JetonId::try_from("jti-fictif-1").unwrap())
            .trace_id(TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736").unwrap());
        let c = if voc.est_commande() {
            c
        } else {
            c.cause(MessageId(Uuid::from_u128(1)))
        };
        c.construire().unwrap()
    }

    fn commande(id: MessageId) -> Enveloppe {
        enveloppe(id, "Consentir", Vocabulaire::AdconCommande, Uuid::nil(), 0)
    }

    fn bus(g: &Arc<Compteur>) -> (Arc<BusCommandesMemoire>, Arc<MagasinAuditMemoire>) {
        let m = Arc::new(MagasinAuditMemoire::new());
        let b = Arc::new(BusCommandesMemoire::new(m.clone()));
        b.enregistrer::<Consentir>(g.clone());
        (b, m)
    }

    // @happy — une commande, un effet, son résultat.
    #[tokio::test]
    async fn une_commande() {
        let g = Arc::new(Compteur::default());
        let (b, _) = bus(&g);
        let r = b
            .dispatch(commande(MessageId::new()), Consentir { objet: Uuid::nil() })
            .await;
        assert_eq!(r, Ok(1));
    }

    // @negative — commande sans gestionnaire : erreur typée du bus.
    #[tokio::test]
    async fn sans_gestionnaire() {
        let b = BusCommandesMemoire::new(Arc::new(MagasinAuditMemoire::new()));
        assert_eq!(
            b.dispatch(commande(MessageId::new()), Consentir { objet: Uuid::nil() })
                .await,
            Err(ErreurConsentir::Bus(ErreurBus::SansGestionnaire(
                "associe.rfc.Consentir"
            )))
        );
    }

    // @edge — le même message 100 fois en concurrence : un effet, le même résultat pour tous ;
    // puis une fois de plus, après coup : même résultat, pas de nouvel effet.
    #[tokio::test]
    async fn cent_envois_concurrents_un_effet() {
        let g = Arc::new(Compteur::default());
        let (b, _) = bus(&g);
        let id = MessageId::new();
        let mut taches = JoinSet::new();
        for _ in 0..100 {
            let b = b.clone();
            taches.spawn(async move {
                b.dispatch(commande(id), Consentir { objet: Uuid::nil() })
                    .await
            });
        }
        let resultats = taches.join_all().await;
        assert_eq!(resultats.len(), 100);
        assert!(resultats.iter().all(|r| *r == Ok(1)));
        assert_eq!(
            b.dispatch(commande(id), Consentir { objet: Uuid::nil() })
                .await,
            Ok(1)
        );
        assert_eq!(g.effets.load(Ordering::SeqCst), 1);
        let autre = b
            .dispatch(commande(MessageId::new()), Consentir { objet: Uuid::nil() })
            .await;
        assert_eq!(autre, Ok(2));
    }

    // @edge — une erreur n'est pas mémorisée : le même message peut être rejoué.
    #[tokio::test]
    async fn erreur_non_memorisee() {
        let refuse = Arc::new(Compteur {
            refuser: true,
            ..Compteur::default()
        });
        let (b, _) = bus(&refuse);
        let id = MessageId::new();
        let c = || Consentir { objet: Uuid::nil() };
        assert_eq!(
            b.dispatch(commande(id), c()).await,
            Err(ErreurConsentir::Refuse)
        );
        b.enregistrer::<Consentir>(Arc::new(Compteur::default()));
        assert_eq!(b.dispatch(commande(id), c()).await, Ok(1));
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct ConsentementDonne {
        objet: Uuid,
    }

    impl Charge for ConsentementDonne {
        fn convient_a(&self, t: &TypeMessage) -> bool {
            t.nom_qualifie() == "associe.rfc.ConsentementDonne"
        }
    }

    /// Gestionnaire qui audite : le fait et le message traité sont écrits ensemble.
    struct Auditeur {
        magasin: Arc<MagasinAuditMemoire>,
        signataire: SignataireLocal,
        effets: AtomicU32,
    }

    #[async_trait]
    impl CommandHandler<Consentir> for Auditeur {
        async fn handle(&self, e: &Enveloppe, c: Consentir) -> Result<u32, ErreurConsentir> {
            let n = self.effets.fetch_add(1, Ordering::SeqCst) + 1;
            let fait = enveloppe(
                MessageId::new(),
                "ConsentementDonne",
                Vocabulaire::AdconEvenement,
                c.objet,
                u64::from(n),
            );
            auditer(
                &*self.magasin,
                &self.signataire,
                fait,
                &ConsentementDonne { objet: c.objet },
                e.message_id(),
                &n,
            )
            .await
            .map_err(|_| ErreurConsentir::Refuse)?;
            Ok(n)
        }
    }

    // @edge — après redémarrage (nouveau bus, même magasin), un message déjà traité rend le
    // résultat mémorisé par l'audit, sans nouvel effet ni nouvelle entrée.
    #[tokio::test]
    async fn deja_traite_survit_au_bus() {
        let magasin = Arc::new(MagasinAuditMemoire::new());
        let g = Arc::new(Auditeur {
            magasin: magasin.clone(),
            signataire: SignataireLocal::new("essai").unwrap(),
            effets: AtomicU32::new(0),
        });
        let objet = Uuid::now_v7();
        let id = MessageId::new();
        let premier = BusCommandesMemoire::new(magasin.clone());
        premier.enregistrer::<Consentir>(g.clone());
        assert_eq!(
            premier.dispatch(commande(id), Consentir { objet }).await,
            Ok(1)
        );
        let second = BusCommandesMemoire::new(magasin.clone());
        second.enregistrer::<Consentir>(g.clone());
        assert_eq!(
            second.dispatch(commande(id), Consentir { objet }).await,
            Ok(1)
        );
        assert_eq!(g.effets.load(Ordering::SeqCst), 1);
        let flux = kongruenz_kernel::event_store::StreamId::new("associe.rfc", objet);
        assert_eq!(magasin.charger(&flux).await.unwrap().len(), 1);
        assert_eq!(magasin.deja_traite(id).await.unwrap(), Some(b"1".to_vec()));
        let _ = g.signataire.cle_courante();
    }
}
