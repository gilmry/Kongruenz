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

    async fn marquer(&self, traite: MessageTraite) -> Result<(), ErreurMagasin> {
        let mut c = self.contenu.lock().unwrap_or_else(PoisonError::into_inner);
        let deja = c.traites.contains_key(&traite.message_id);
        if deja {
            return Err(ErreurMagasin::DejaTraite);
        }
        c.traites.insert(traite.message_id, traite.resultat);
        drop(c);
        Ok(())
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

    use crate::essai::Rien;

    fn enveloppe(v: u64) -> Enveloppe {
        crate::essai::enveloppe(uuid::Uuid::nil(), v)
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

    // @happy et @negative — un acte sans effet est marqué sans entrée ; le premier résultat est
    // gardé, un second marquage ou un ajout sous le même message est refusé.
    #[tokio::test]
    async fn marquage_sans_entree() {
        let s = SignataireLocal::new("essai").unwrap();
        let m = MagasinAuditMemoire::new();
        m.marquer(traite(7)).await.unwrap();
        let autre = MessageTraite {
            resultat: vec![9],
            ..traite(7)
        };
        assert_eq!(m.marquer(autre).await, Err(ErreurMagasin::DejaTraite));
        assert_eq!(m.deja_traite(traite(7).message_id).await, Ok(Some(vec![7])));
        let e1 = entree(&s, None, enveloppe(1)).await;
        assert_eq!(
            m.ajouter(e1.clone(), traite(7)).await,
            Err(ErreurMagasin::DejaTraite)
        );
        assert!(m.charger(&e1.flux()).await.unwrap().is_empty());
    }
}
