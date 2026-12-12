//! Registre des clés publiques et dépôt d'ancres en mémoire (ADR-011, tests et développement).

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;
use kongruenz_kernel::audit::CleId;
use kongruenz_kernel::cles::{Ancre, DepotAncre, ErreurDepot, ErreurRegistre, RegistreCles};

/// Registre des clés publiques en mémoire, ajout seul.
#[derive(Debug, Default)]
pub struct RegistreClesMemoire {
    cles: Mutex<BTreeMap<CleId, [u8; 32]>>,
}

impl RegistreClesMemoire {
    /// Un registre vide.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl RegistreCles for RegistreClesMemoire {
    async fn consigner(&self, id: &CleId, publique: [u8; 32]) -> Result<(), ErreurRegistre> {
        let mut cles = self.cles.lock().unwrap_or_else(PoisonError::into_inner);
        let existante = *cles.entry(id.clone()).or_insert(publique);
        drop(cles);
        if existante == publique {
            Ok(())
        } else {
            Err(ErreurRegistre::Conflit)
        }
    }

    async fn toutes(&self) -> Result<Vec<(CleId, [u8; 32])>, ErreurRegistre> {
        let cles = self.cles.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(cles.iter().map(|(id, c)| (id.clone(), *c)).collect())
    }
}

/// Dépôt d'ancres en mémoire : garde chaque ancre déposée, dans l'ordre.
#[derive(Debug, Default)]
pub struct DepotAncreMemoire {
    ancres: Mutex<Vec<Ancre>>,
}

impl DepotAncreMemoire {
    /// Un dépôt vide.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Les ancres déposées.
    #[must_use]
    pub fn ancres(&self) -> Vec<Ancre> {
        self.ancres
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

#[async_trait]
impl DepotAncre for DepotAncreMemoire {
    async fn deposer(&self, ancre: Ancre) -> Result<(), ErreurDepot> {
        self.ancres
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(ancre);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kongruenz_kernel::audit::{RaisonRupture, Signataire, Verdict, sceller};
    use kongruenz_kernel::cles::{ErreurAncrer, ancrer, archiver, verifier_flux};
    use kongruenz_kernel::enveloppe::{Enveloppe, MessageId};
    use kongruenz_kernel::event_store::{Hash32, StreamId, Version};
    use kongruenz_kernel::faits::{LectureAudit, MagasinAudit, MessageTraite};

    use crate::{MagasinAuditMemoire, SignataireLocal};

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

    fn flux() -> StreamId {
        StreamId::new("associe.rfc", uuid::Uuid::nil())
    }

    /// Trois entrées signées, ajoutées au magasin.
    async fn chaine(m: &MagasinAuditMemoire, s: &dyn Signataire) {
        let mut precedent = None;
        for v in 1..=3 {
            let e = sceller(precedent.as_ref(), enveloppe(v), &Rien {}, s)
                .await
                .unwrap();
            m.ajouter(
                e.clone(),
                MessageTraite {
                    message_id: MessageId::new(),
                    resultat: Vec::new(),
                },
            )
            .await
            .unwrap();
            precedent = Some(e);
        }
    }

    // @happy et @negative — ajout seul : la même clé se rejoue, une autre sous le même
    // identifiant est refusée et la première reste.
    #[tokio::test]
    async fn registre_ajout_seul() {
        let r = RegistreClesMemoire::new();
        let id = CleId::try_from("bao-v1").unwrap();
        assert_eq!(r.consigner(&id, [7; 32]).await, Ok(()));
        assert_eq!(r.consigner(&id, [7; 32]).await, Ok(()));
        assert_eq!(
            r.consigner(&id, [8; 32]).await,
            Err(ErreurRegistre::Conflit)
        );
        assert_eq!(r.toutes().await, Ok(vec![(id, [7; 32])]));
    }

    // @happy — la vérification ne lit que le magasin et le registre : le signataire peut avoir
    // disparu (abandonné ici), la chaîne vérifie encore.
    #[tokio::test]
    async fn verification_sans_signataire() {
        let m = MagasinAuditMemoire::new();
        let r = RegistreClesMemoire::new();
        {
            let s = SignataireLocal::new("essai").unwrap();
            assert_eq!(archiver(&r, &s.trousseau()).await, Ok(1));
            chaine(&m, &s).await;
        }
        let v = verifier_flux(&m, &r, &flux()).await.unwrap();
        assert!(matches!(v, Verdict::Intacte { entrees: 3, .. }), "{v:?}");
    }

    // @negative — une `cle_id` absente du registre : rupture `cle_inconnue` à la première entrée.
    #[tokio::test]
    async fn cle_absente_du_registre() {
        let m = MagasinAuditMemoire::new();
        let s = SignataireLocal::new("essai").unwrap();
        chaine(&m, &s).await;
        let vide = RegistreClesMemoire::new();
        assert_eq!(
            verifier_flux(&m, &vide, &flux()).await,
            Ok(Verdict::Rompue {
                version: Version(1),
                raison: RaisonRupture::CleInconnue
            })
        );
        // Une autre clé sous un autre nom n'y change rien.
        let autre = SignataireLocal::new("autre").unwrap();
        let r = RegistreClesMemoire::new();
        archiver(&r, &autre.trousseau()).await.unwrap();
        assert!(matches!(
            verifier_flux(&m, &r, &flux()).await,
            Ok(Verdict::Rompue {
                raison: RaisonRupture::CleInconnue,
                ..
            })
        ));
    }

    // @happy et @negative — l'ancre porte le dernier hachage et les clés publiques ; une chaîne
    // rompue n'est jamais ancrée.
    #[tokio::test]
    #[allow(
        clippy::many_single_char_names,
        reason = "test : magasin, registre, dépôt, signataire, ancre"
    )]
    async fn ancrage_zone_3() {
        let m = MagasinAuditMemoire::new();
        let r = RegistreClesMemoire::new();
        let d = DepotAncreMemoire::new();
        let s = SignataireLocal::new("essai").unwrap();
        archiver(&r, &s.trousseau()).await.unwrap();
        let vide = ancrer(&m, &r, &d, &flux()).await.unwrap();
        assert_eq!(
            (vide.version, vide.dernier_hash),
            (Version(0), Hash32::GENESIS)
        );
        chaine(&m, &s).await;
        let a = ancrer(&m, &r, &d, &flux()).await.unwrap();
        let derniere = m.charger(&flux()).await.unwrap().pop().unwrap();
        assert_eq!(a.version, Version(3));
        assert_eq!(a.dernier_hash, derniere.hash_entree);
        assert_eq!(a.cles, r.toutes().await.unwrap());
        assert_eq!(d.ancres().len(), 2);

        let vide = RegistreClesMemoire::new();
        assert!(matches!(
            ancrer(&m, &vide, &d, &flux()).await,
            Err(ErreurAncrer::ChaineRompue(Verdict::Rompue { .. }))
        ));
        assert_eq!(d.ancres().len(), 2);
    }
}
