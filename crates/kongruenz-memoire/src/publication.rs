//! Preuve de l'ordre de publication par flux (B-8) : `PublicationOrdonnee` du noyau sur le magasin
//! et le signataire en mémoire, sous des commandes concurrentes.

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex, PoisonError};

    use async_trait::async_trait;
    use kongruenz_kernel::audit::{ErreurAudit, Signataire, flux_de};
    use kongruenz_kernel::enveloppe::MessageId;
    use kongruenz_kernel::event_bus::EventBus;
    use kongruenz_kernel::event_store::{StreamId, Version};
    use kongruenz_kernel::faits::{
        AbonneLecteur, ErreurAuditer, ErreurMagasin, FaitAudite, Lecteur, LectureAudit, RaisonRefus,
    };
    use kongruenz_kernel::publication::{ErreurPublication, PublicationOrdonnee};
    use kongruenz_kernel::result::KernelResult;
    use uuid::Uuid;

    use crate::essai::{Rien, enveloppe};
    use crate::{MagasinAuditMemoire, SignataireLocal};

    /// Projection d'essai : les versions appliquées, dans l'ordre.
    struct Versions;

    impl Lecteur for Versions {
        type Etat = Vec<(StreamId, u64)>;
        const TYPES: &'static [&'static str] = &["associe.rfc.Proposee"];
        fn appliquer(etat: &mut Self::Etat, fait: &FaitAudite) {
            let e = fait.entree();
            etat.push((e.flux(), e.version().0));
        }
    }

    /// Bus qui note l'ordre de publication, remet le fait à un abonné vérifiant, et retarde la
    /// publication des versions impaires (ce qui ouvre la course sans verrou).
    struct BusLent {
        ordre: Mutex<Vec<(StreamId, u64)>>,
        abonne: AbonneLecteur<Versions>,
        retard: u32,
    }

    #[async_trait]
    impl EventBus for BusLent {
        async fn publish(&self, fait: FaitAudite) -> KernelResult<()> {
            if fait.entree().version().0 % 2 == 1 {
                for _ in 0..self.retard {
                    tokio::task::yield_now().await;
                }
            }
            let e = fait.entree();
            self.ordre
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push((e.flux(), e.version().0));
            self.abonne.recevoir(&fait).await;
            Ok(())
        }
    }

    struct Banc {
        magasin: Arc<MagasinAuditMemoire>,
        bus: Arc<BusLent>,
        publication: Arc<PublicationOrdonnee>,
    }

    fn banc(retard: u32) -> Banc {
        let s = SignataireLocal::new("essai").unwrap();
        let magasin = Arc::new(MagasinAuditMemoire::new());
        let lecture: Arc<dyn LectureAudit> = magasin.clone();
        let bus = Arc::new(BusLent {
            ordre: Mutex::new(Vec::new()),
            abonne: AbonneLecteur::new(s.trousseau(), lecture),
            retard,
        });
        let signataire: Arc<dyn Signataire> = Arc::new(s);
        let publication = Arc::new(PublicationOrdonnee::new(
            magasin.clone(),
            signataire,
            bus.clone(),
        ));
        Banc {
            magasin,
            bus,
            publication,
        }
    }

    fn publiees(b: &Banc, flux: &StreamId) -> Vec<u64> {
        b.bus
            .ordre
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter(|(f, _)| f == flux)
            .map(|(_, v)| *v)
            .collect()
    }

    /// Vrai dès que le flux a `n` entrées ; faux au bout du délai (marqueur de la boucle).
    async fn attendre_entrees(m: &MagasinAuditMemoire, flux: &StreamId, n: usize) -> bool {
        for _ in 0..100_000 {
            if m.charger(flux).await.unwrap().len() >= n {
                return true;
            }
            tokio::task::yield_now().await;
        }
        false
    }

    // @edge @security — B-8 : la version 2 est ajoutée pendant que la version 1 se publie ; elle
    // ne part qu'après, et l'abonné ne voit aucun fait en avance. Répété sur vingt flux.
    #[tokio::test]
    async fn publication_dans_l_ordre_du_flux() {
        let b = banc(200);
        for _ in 0..20 {
            let agregat = Uuid::now_v7();
            let flux = flux_de(&enveloppe(agregat, 1));
            let p = b.publication.clone();
            let premiere = tokio::spawn(async move {
                p.auditer_et_publier(enveloppe(agregat, 1), &Rien {}, MessageId::new(), &1u8)
                    .await
            });
            assert!(
                attendre_entrees(&b.magasin, &flux, 1).await,
                "délai dépassé"
            );
            let p = b.publication.clone();
            let seconde = tokio::spawn(async move {
                p.auditer_et_publier(enveloppe(agregat, 2), &Rien {}, MessageId::new(), &2u8)
                    .await
            });
            premiere.await.unwrap().unwrap();
            seconde.await.unwrap().unwrap();
            assert_eq!(publiees(&b, &flux), vec![1, 2]);
            assert_eq!(b.bus.abonne.version(&flux), Version(2));
        }
        assert_eq!(b.bus.abonne.refus(RaisonRefus::HorsOrdre), 0);
        assert_eq!(b.publication.flux_verrouilles(), 0);
    }

    const fn conflit(e: &ErreurPublication) -> bool {
        matches!(
            e,
            ErreurPublication::Auditer(
                ErreurAuditer::Audit(ErreurAudit::VersionInattendue { .. })
                    | ErreurAuditer::Magasin(ErreurMagasin::ConflitDeVersion { .. })
            )
        )
    }

    // @edge — quatre tâches par flux sur deux flux, chacune réessaie sur conflit : chaque flux
    // est publié dans l'ordre 1..=4, l'abonné applique tout sans refus. Répété dix fois.
    #[tokio::test]
    async fn quatre_taches_deux_flux() {
        let banc_ = banc(50);
        for _ in 0..10 {
            let agregats = [Uuid::now_v7(), Uuid::now_v7()];
            let mut taches = Vec::new();
            for agregat in agregats.into_iter().cycle().take(8) {
                let publication = banc_.publication.clone();
                let magasin = banc_.magasin.clone();
                taches.push(tokio::spawn(async move {
                    let flux = flux_de(&enveloppe(agregat, 1));
                    for _ in 0..10_000 {
                        let tete = magasin.charger(&flux).await.unwrap().len();
                        let version = u64::try_from(tete).unwrap() + 1;
                        match publication
                            .auditer_et_publier(
                                enveloppe(agregat, version),
                                &Rien {},
                                MessageId::new(),
                                &version,
                            )
                            .await
                        {
                            Ok(_) => return Ok(()),
                            Err(e) if conflit(&e) => tokio::task::yield_now().await,
                            Err(e) => return Err(e.to_string()),
                        }
                    }
                    Err("délai dépassé".to_owned())
                }));
            }
            for t in taches {
                t.await.unwrap().unwrap();
            }
            for agregat in agregats {
                let flux = flux_de(&enveloppe(agregat, 1));
                assert_eq!(publiees(&banc_, &flux), vec![1, 2, 3, 4]);
                assert_eq!(banc_.bus.abonne.version(&flux), Version(4));
            }
        }
        assert_eq!(banc_.bus.abonne.refus(RaisonRefus::HorsOrdre), 0);
        assert_eq!(banc_.publication.flux_verrouilles(), 0);
    }
}
