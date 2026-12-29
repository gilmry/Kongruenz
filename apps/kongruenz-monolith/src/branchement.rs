//! Branchement des adaptateurs réels (story 4.5b, attente-4.5 E-1) : base de l'OS (journal
//! d'audit, rôle applicatif), OpenBao transit (signature), Keycloak (jetons et déconnexions). Le
//! déploiement consenti (story L.3) écrit dans le même magasin d'audit, sous les mêmes jetons et
//! la même signature que l'associé ; l'OS d'entité (story E1.1) aussi. La vue des demandes (story L.3b) se reconstruit depuis le
//! même magasin au démarrage, avec celle de l'associé, puis suit les faits qu'il écrit.
//! Habilitations et révocations restent en mémoire du processus, comme le veut la tranche
//! (ADR-012 : bornées par `exp`). Un redémarrage vide les habilitations (la commande suivante
//! revérifie le jeton) mais aussi les révocations : un jeton révoqué avant le redémarrage est de
//! nouveau accepté jusqu'à son `exp` (au plus 5 minutes), limite consignée (attente-4.5 E-11).
//!
//! Le binaire démarre même si une dépendance ne répond pas encore (OpenBao scellé, base en
//! levée) : `/sante` répond, `/pret` dit 503, et chaque commande qui aurait besoin de la
//! dépendance absente est refusée ou échoue, jamais acceptée. Aucun redémarrage en boucle.

use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use associe_application::lecture::SourceTrousseau;
use associe_application::{
    ErreurJournal, JournalAudit, Lecture, Politique, Projection, ServiceAssocie,
};
use associe_http::ponts::{JetonsNoyau, RevocationsNoyau};
use associe_http::{Assemblage, Sonde};
use associe_postgres::JournalPostgres;
use async_trait::async_trait;
use deploiement_application::{LectureDeploiements, ServiceDeploiement, VueDeploiements};
use entite_application::ServiceEntite;
use kongruenz_kernel::audit::{CleId, ErreurSignataire, Signataire, SignatureEntree, Trousseau};
use kongruenz_kernel::event_store::Hash32;
use kongruenz_kernel::time::{Clock, SystemClock};
use kongruenz_keycloak::{JwksHttp, SourceJwks, VerificateurKeycloak};
use kongruenz_memoire::{HabilitationsMemoire, RevocationsMemoire};
use kongruenz_openbao::{JetonAcces, SignataireOpenBao};
use kongruenz_postgres::MagasinAuditPostgres;

use crate::aiguillage::{PontDeploiement, PontEntite, PontLecture};
use crate::config::Configuration;

/// Période des tâches de fond : purge des habilitations et révocations échues, relecture de la
/// vue tant qu'elle n'est pas reconstruite.
const PERIODE: Duration = Duration::from_secs(30);

/// Signataire OpenBao connecté à la demande : tant qu'OpenBao ne répond pas (scellé, absent),
/// toute signature est `Indisponible` et rien n'est écrit (A-9). Une connexion réussie relit le
/// trousseau des clés publiques, que la vue et la vérification lisent.
pub struct SignataireDiffere {
    config: Configuration,
    courant: tokio::sync::Mutex<Option<Arc<SignataireOpenBao>>>,
    trousseau: Arc<RwLock<Trousseau>>,
    /// Dernière clé vue au trousseau.
    vue: RwLock<Option<CleId>>,
    defaut: CleId,
}

impl std::fmt::Debug for SignataireDiffere {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignataireDiffere")
            .field("cle", &self.config.bao_cle)
            .finish_non_exhaustive()
    }
}

impl SignataireDiffere {
    fn new(config: Configuration) -> Result<Self, &'static str> {
        let defaut =
            CleId::try_from(format!("{}-v1", config.bao_prefixe)).map_err(|_| "KZ_BAO_PREFIXE")?;
        Ok(Self {
            config,
            courant: tokio::sync::Mutex::new(None),
            trousseau: Arc::new(RwLock::new(Trousseau::new())),
            vue: RwLock::new(None),
            defaut,
        })
    }

    /// Le signataire connecté, ou une tentative de connexion ; `None` si OpenBao ne répond pas
    /// ou refuse.
    async fn obtenir(&self) -> Option<Arc<SignataireOpenBao>> {
        let mut courant = self.courant.lock().await;
        if let Some(s) = courant.as_ref() {
            return Some(s.clone());
        }
        let c = &self.config;
        let s = SignataireOpenBao::connecter(
            &c.bao_adresse,
            &c.bao_montage,
            &c.bao_cle,
            &c.bao_prefixe,
            JetonAcces::new(c.bao_jeton.clone()),
        )
        .await
        .map_err(|e| println!("OpenBao : {e}"))
        .ok()?;
        let s = Arc::new(s);
        *courant = Some(s.clone());
        drop(courant);
        Some(s)
    }

    /// Relit la clé de transit : vrai si OpenBao répond et que la clé est conforme ; le trousseau
    /// est mis à jour (rotation).
    async fn sonder(&self) -> bool {
        let Some(s) = self.obtenir().await else {
            return false;
        };
        let t = match s.trousseau().await {
            Ok(t) => t,
            Err(e) => {
                println!("OpenBao : {e}");
                return false;
            }
        };
        *self
            .trousseau
            .write()
            .unwrap_or_else(PoisonError::into_inner) = t;
        *self.vue.write().unwrap_or_else(PoisonError::into_inner) = Some(s.cle_courante());
        true
    }

    fn source_trousseau(&self) -> SourceTrousseau {
        let t = self.trousseau.clone();
        Arc::new(move || t.read().unwrap_or_else(PoisonError::into_inner).clone())
    }
}

#[async_trait]
impl Signataire for SignataireDiffere {
    async fn signer(&self, hash_entree: &Hash32) -> Result<SignatureEntree, ErreurSignataire> {
        let s = self.obtenir().await.ok_or(ErreurSignataire::Indisponible)?;
        let signature = s.signer(hash_entree).await?;
        // Une clé de version nouvelle (rotation) entre au trousseau avant que la vue la lise.
        let connue = self
            .vue
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_some_and(|v| *v == signature.cle_id);
        if !connue {
            self.sonder().await;
        }
        Ok(signature)
    }

    fn cle_courante(&self) -> CleId {
        self.vue
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            .unwrap_or_else(|| self.defaut.clone())
    }
}

/// `/pret` : la base répond, OpenBao signe avec une clé conforme, le JWKS du royaume se lit, et
/// la vue est reconstruite depuis la base.
struct SondeReelle {
    magasin: MagasinAuditPostgres,
    signataire: Arc<SignataireDiffere>,
    jwks: JwksHttp,
    vue_prete: Arc<std::sync::atomic::AtomicBool>,
}

#[async_trait]
impl Sonde for SondeReelle {
    async fn pret(&self) -> bool {
        self.vue_prete.load(std::sync::atomic::Ordering::Acquire)
            && self.magasin.joignable().await
            && self.signataire.sonder().await
            && self.jwks.charger().await.is_ok()
    }
}

/// Monte l'OS sur ses adaptateurs réels. Rend l'assemblage servi ; les tâches de fond (vue,
/// purges) sont lancées dans le système actix courant.
///
/// # Errors
/// Le nom de la variable dont la valeur ne se laisse pas brancher (jamais la valeur).
pub fn assembler(config: &Configuration) -> Result<Assemblage, &'static str> {
    let horloge: Arc<dyn Clock> = Arc::new(SystemClock);
    let magasin = MagasinAuditPostgres::paresseux(&config.base_url).map_err(|_| "KZ_BASE_URL")?;
    let journal = Arc::new(JournalPostgres::new(magasin.clone()));
    let signataire = Arc::new(SignataireDiffere::new(config.clone())?);
    let trousseau = signataire.source_trousseau();

    let mut kc = kongruenz_keycloak::Configuration::new(
        config.kc_emetteur.clone(),
        config.kc_audience.clone(),
    );
    kc.audiences_deconnexion
        .clone_from(&config.kc_audiences_deconnexion);
    let jwks = JwksHttp::new(config.kc_jwks.clone()).map_err(|_| "KZ_KC_JWKS")?;
    let verificateur = Arc::new(VerificateurKeycloak::new(
        Arc::new(jwks.clone()),
        horloge.clone(),
        kc,
    ));

    let habilitations = Arc::new(HabilitationsMemoire::new());
    let retention =
        chrono::Duration::from_std(config.retention).map_err(|_| "KZ_RETENTION_SECONDES")?;
    let revocations = Arc::new(RevocationsMemoire::new(retention));
    let mut service = ServiceAssocie::new(
        journal.clone(),
        habilitations.clone(),
        // Le même registre que celui où `POST /v1/revocations` inscrit (A-14, option A).
        revocations.clone(),
        signataire.clone(),
        horloge.clone(),
        Politique::default(),
    )
    .map_err(|_| "table des vocabulaires")?;
    // Le déploiement consenti (story L.3) : les **mêmes** habilitations (le `jti` déposé par la
    // vérification du jeton), révocations, signataire et horloge que l'associé, et le même magasin
    // d'audit (la vérification d'un flux relit ce qu'il écrit).
    let mut deploiement = ServiceDeploiement::new(
        Arc::new(magasin.clone()),
        habilitations.clone(),
        revocations.clone(),
        signataire.clone(),
        horloge.clone(),
        deploiement_application::Politique::default(),
    )
    .map_err(|_| "table des vocabulaires du déploiement")?;
    // L'OS d'entité (story E1.1) : les mêmes ports encore. Aucune vue à reconstruire (story E5.1).
    let entite = ServiceEntite::new(
        Arc::new(magasin.clone()),
        habilitations.clone(),
        revocations.clone(),
        signataire.clone(),
        horloge.clone(),
        entite_application::Politique::default(),
    )
    .map_err(|_| "table des vocabulaires de l'entité")?;
    let projection = Arc::new(Projection::new(trousseau.clone()));
    service.abonner(projection.clone());
    let vue = Arc::new(VueDeploiements::new(trousseau.clone()));
    deploiement.abonner(vue.clone());
    let lecture_deploiements = LectureDeploiements::new(
        vue.clone(),
        Arc::new(magasin.clone()),
        trousseau.clone(),
        horloge.clone(),
    );
    let lecture = Lecture::new(
        journal.clone(),
        projection.clone(),
        trousseau,
        horloge.clone(),
    );

    let vue_prete = Arc::new(std::sync::atomic::AtomicBool::new(false));
    lancer_taches(
        journal,
        Vues {
            projection,
            deploiements: vue,
        },
        signataire.clone(),
        vue_prete.clone(),
        habilitations.clone(),
        revocations.clone(),
        horloge.clone(),
    );
    Ok(Assemblage {
        service: Arc::new(service),
        lecture: Arc::new(lecture),
        jetons: Arc::new(JetonsNoyau::new(verificateur.clone(), habilitations)),
        horloge,
        sonde: Arc::new(SondeReelle {
            magasin,
            signataire,
            jwks,
            vue_prete,
        }),
        revocations: Arc::new(RevocationsNoyau::new(verificateur, revocations)),
        modules: vec![
            Arc::new(PontDeploiement::new(Arc::new(deploiement))),
            Arc::new(PontEntite::new(Arc::new(entite))),
        ],
        deploiements: Some(Arc::new(PontLecture::new(Arc::new(lecture_deploiements)))),
    })
}

/// Les deux vues reconstruites au démarrage depuis le magasin d'audit.
struct Vues {
    projection: Arc<Projection>,
    deploiements: Arc<VueDeploiements>,
}

/// Reconstruit la vue des demandes depuis le journal, page après page (story L.3b). Ce qui est
/// déjà appliqué par un fait neuf reçu entre-temps est ignoré.
///
/// # Errors
/// Journal indisponible.
async fn reconstruire_deploiements(
    journal: &JournalPostgres,
    vue: &VueDeploiements,
) -> Result<(), ErreurJournal> {
    let mut apres = 0;
    loop {
        let lot = journal.lire(apres, 500).await?;
        let Some((derniere, _)) = lot.last() else {
            return Ok(());
        };
        apres = *derniere;
        vue.rejouer(lot.iter().map(|(_, e)| e));
    }
}

/// Vue reconstruite depuis la base (relancée tant que la base ou OpenBao ne répondent pas), puis
/// purge périodique des habilitations et révocations échues.
fn lancer_taches(
    journal: Arc<JournalPostgres>,
    vues: Vues,
    signataire: Arc<SignataireDiffere>,
    vue_prete: Arc<std::sync::atomic::AtomicBool>,
    habilitations: Arc<HabilitationsMemoire>,
    revocations: Arc<RevocationsMemoire>,
    horloge: Arc<dyn Clock>,
) {
    actix_web::rt::spawn(async move {
        // Le trousseau d'abord : sans lui, la vue refuserait chaque fait relu.
        // Chaque échec dit son étape et son erreur (messages fixes, jamais une valeur).
        loop {
            if !signataire.sonder().await {
                println!("vue : OpenBao refuse ou ne répond pas, nouvel essai dans 5 s");
            } else if let Err(e) = vues.projection.reconstruire(journal.as_ref()).await {
                println!("vue : base, {e}, nouvel essai dans 5 s");
            } else if let Err(e) =
                reconstruire_deploiements(journal.as_ref(), &vues.deploiements).await
            {
                println!("vue des déploiements : base, {e}, nouvel essai dans 5 s");
            } else {
                break;
            }
            actix_web::rt::time::sleep(Duration::from_secs(5)).await;
        }
        vue_prete.store(true, std::sync::atomic::Ordering::Release);
        println!("vue : reconstruite depuis la base");
        loop {
            actix_web::rt::time::sleep(PERIODE).await;
            let maintenant = horloge.now();
            habilitations.purger(maintenant);
            revocations.purger(maintenant);
        }
    });
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "cible de test")]
    use super::*;
    use crate::tests::un_seul_prend;
    use kongruenz_contrat::TypeMessage as T;

    // @happy — TE-E08 (story E1.1) : l'assemblage sur les adaptateurs réels monte l'entité. Aucun
    // service n'est joint : les adresses ne mènent nulle part, l'assemblage est paresseux. Que
    // l'entité partage les habilitations du binaire se prouve au gate `services`.
    #[actix_web::test]
    async fn l_entite_est_montee_sur_les_adaptateurs_reels() {
        let config = crate::config::lire(|n| {
            let v = match n {
                "KZ_BASE_URL" => "postgres://essai@127.0.0.1:1/essai",
                "KZ_BAO_ADRESSE" | "KZ_KC_EMETTEUR" | "KZ_KC_JWKS" => "http://127.0.0.1:1",
                "KZ_BAO_JETON" | "KZ_BAO_CLE" | "KZ_KC_AUDIENCES_DECONNEXION" => "essai",
                _ => return None,
            };
            Some(v.to_owned())
        })
        .unwrap()
        .unwrap();
        let a = assembler(&config).unwrap();
        for t in [
            T::EntiteProposerConstitution,
            T::EntiteConsentirConstitution,
            T::DeploiementDemander,
        ] {
            assert!(un_seul_prend(&a, t), "{t:?}");
        }
    }
}
