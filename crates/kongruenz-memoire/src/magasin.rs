//! Magasin d'audit en mémoire du processus (tests et développement, ADR-011).
//!
//! Ajout seul : aucune méthode ne modifie ni ne retire une entrée. L'entrée et le message traité
//! sont écrits sous un seul verrou : l'un ne va pas sans l'autre.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;
use kongruenz_kernel::audit::EntreeAudit;
use kongruenz_kernel::enveloppe::MessageId;
use kongruenz_kernel::event_store::{StreamId, Version};
use kongruenz_kernel::faits::{
    ErreurMagasin, LectureAudit, MagasinAudit, MessageTraite, MessagesTraites,
};

#[derive(Debug, Default)]
struct Contenu {
    flux: HashMap<StreamId, Vec<EntreeAudit>>,
    traites: HashMap<MessageId, Vec<u8>>,
}

/// Magasin d'audit en mémoire.
#[derive(Debug, Default)]
pub struct MagasinAuditMemoire {
    contenu: Mutex<Contenu>,
}

impl MagasinAuditMemoire {
    /// Un magasin vide.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl LectureAudit for MagasinAuditMemoire {
    async fn charger(&self, flux: &StreamId) -> Result<Vec<EntreeAudit>, ErreurMagasin> {
        Ok(self
            .contenu
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .flux
            .get(flux)
            .cloned()
            .unwrap_or_default())
    }
}

#[async_trait]
impl MessagesTraites for MagasinAuditMemoire {
    async fn deja_traite(&self, id: MessageId) -> Result<Option<Vec<u8>>, ErreurMagasin> {
        Ok(self
            .contenu
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .traites
            .get(&id)
            .cloned())
    }
}

#[async_trait]
impl MagasinAudit for MagasinAuditMemoire {
    async fn ajouter(
        &self,
        entree: EntreeAudit,
        traite: MessageTraite,
    ) -> Result<(), ErreurMagasin> {
        let mut c = self.contenu.lock().unwrap_or_else(PoisonError::into_inner);
        if c.traites.contains_key(&traite.message_id) {
            return Err(ErreurMagasin::DejaTraite);
        }
        let flux = c.flux.entry(entree.flux()).or_default();
        let attendue = Version(u64::try_from(flux.len()).unwrap_or(u64::MAX)).next();
        if entree.version() != attendue {
            return Err(ErreurMagasin::ConflitDeVersion {
                attendue,
                recue: entree.version(),
            });
        }
        flux.push(entree);
        c.traites.insert(traite.message_id, traite.resultat);
        drop(c);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kongruenz_kernel::audit::{Signataire, sceller};
    use kongruenz_kernel::enveloppe::Enveloppe;

    use crate::SignataireLocal;

    fn traite(n: u128) -> MessageTraite {
        MessageTraite {
            message_id: MessageId(uuid::Uuid::from_u128(n)),
            resultat: vec![u8::try_from(n).unwrap()],
        }
    }

    async fn entree(
        s: &dyn Signataire,
        precedent: Option<&EntreeAudit>,
        e: Enveloppe,
    ) -> EntreeAudit {
        sceller(precedent, e, &Rien {}, s).await.unwrap()
    }

    #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
    struct Rien {}

    impl kongruenz_kernel::vocabulaire::Charge for Rien {
        fn convient_a(&self, _t: &kongruenz_kernel::enveloppe::TypeMessage) -> bool {
            true
        }
    }

    fn enveloppe(v: u64) -> Enveloppe {
        use kongruenz_kernel::enveloppe::{
            ActeurId, JetonId, NatureActeur, NomType, Role, Segment, TraceId, TypeMessage,
            Vocabulaire,
        };
        Enveloppe::constructeur()
            .message_id(MessageId::new())
            .type_message(TypeMessage::new(
                Segment::try_from("associe").unwrap(),
                Segment::try_from("rfc").unwrap(),
                NomType::try_from("Proposee").unwrap(),
                std::num::NonZeroU64::MIN,
            ))
            .vocabulaire(Vocabulaire::AdconEvenement)
            .survenu_le(kongruenz_kernel::time::OccurredAt(
                chrono::TimeZone::with_ymd_and_hms(&chrono::Utc, 2026, 12, 12, 10, 0, 0).unwrap(),
            ))
            .agregat_id(uuid::Uuid::nil())
            .agregat_version(Version(v))
            .acteur(ActeurId::try_from("sujet-fictif-1").unwrap())
            .nature_acteur(NatureActeur::Personne)
            .role(Role::try_from("associe").unwrap())
            .jeton_id(JetonId::try_from("jti-fictif-1").unwrap())
            .trace_id(TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736").unwrap())
            .cause(MessageId(uuid::Uuid::from_u128(1)))
            .construire()
            .unwrap()
    }

    // @happy et @negative — ajout dans l'ordre ; version en conflit et message déjà traité
    // refusés sans rien écrire.
    #[tokio::test]
    async fn ajout_ordonne_et_idempotent() {
        let s = SignataireLocal::new("essai").unwrap();
        let m = MagasinAuditMemoire::new();
        let e1 = entree(&s, None, enveloppe(1)).await;
        let e2 = entree(&s, Some(&e1), enveloppe(2)).await;
        assert_eq!(
            m.ajouter(e2.clone(), traite(2)).await,
            Err(ErreurMagasin::ConflitDeVersion {
                attendue: Version(1),
                recue: Version(2)
            })
        );
        m.ajouter(e1.clone(), traite(1)).await.unwrap();
        assert_eq!(
            m.ajouter(e2.clone(), traite(1)).await,
            Err(ErreurMagasin::DejaTraite)
        );
        assert_eq!(m.charger(&e1.flux()).await.unwrap(), vec![e1.clone()]);
        m.ajouter(e2.clone(), traite(2)).await.unwrap();
        assert_eq!(m.charger(&e1.flux()).await.unwrap(), vec![e1, e2]);
        assert_eq!(m.deja_traite(traite(2).message_id).await, Ok(Some(vec![2])));
        assert_eq!(m.deja_traite(traite(3).message_id).await, Ok(None));
    }
}
