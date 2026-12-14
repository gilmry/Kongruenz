//! Story 4.5b : ponts de l'adaptateur HTTP vers les ports du noyau (`ponts`). Un jeton vérifié
//! par le `VerificateurJeton` du noyau dépose son habilitation ; un `logout_token` vérifié par le
//! `VerificateurDeconnexion` du noyau s'inscrit au registre des révocations, le même que celui
//! du service (A-14, option A) : la commande suivante de la session fermée est refusée.
//! Vérificateurs fictifs, données fictives ; Keycloak lui-même est jugé par le gate `services`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

#[path = "../../associe-application/tests/commun/mod.rs"]
mod commun;
mod commun_http;

use std::sync::Arc;

use actix_web::http::StatusCode;
use actix_web::test::TestRequest;
use associe_http::ponts::{JetonsNoyau, RevocationsNoyau};
use associe_http::{Assemblage, RefusJeton};
use async_trait::async_trait;
use commun::*;
use commun_http::*;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::enveloppe::{ActeurId, JetonId, NatureActeur, Role, SessionId};
use kongruenz_kernel::habilitation::{
    ErreurJeton, Habilitation, Habilitations, JetonVerifie, Niveau, Portee,
};
use kongruenz_kernel::revocation::{Deconnexion, VerificateurDeconnexion};
use kongruenz_kernel::time::{FixedClock, OccurredAt};
use kongruenz_memoire::VerificateurFictif;
use serde_json::{Value, json};

/// Le jeton fictif d'un associé de session `sid-fictif-1`.
fn verifie(b: &Banc, jti: &str) -> JetonVerifie {
    JetonVerifie {
        jti: JetonId::try_from(jti).unwrap(),
        habilitation: Habilitation {
            sujet: ActeurId::try_from("sujet-fictif-1").unwrap(),
            nature_acteur: NatureActeur::Personne,
            role: Role::try_from("associe").unwrap(),
            portees: PORTEES
                .iter()
                .map(|p| Portee::try_from(*p).unwrap())
                .collect(),
            niveau: Niveau(2),
            expire_le: OccurredAt(b.maintenant.0 + chrono::Duration::seconds(300)),
            emis_le: b.maintenant,
            session: Some(SessionId::try_from("sid-fictif-1").unwrap()),
        },
    }
}

/// Déconnexions fictives : `deconnexion-1` ferme la session `sid-fictif-1` ; `panne` ne répond
/// pas ; tout autre texte est refusé.
struct Deconnexions(OccurredAt);

#[async_trait]
impl VerificateurDeconnexion for Deconnexions {
    async fn verifier_deconnexion(&self, brut: &str) -> Result<Deconnexion, ErreurJeton> {
        match brut {
            "deconnexion-1" => Ok(Deconnexion::new(
                None,
                Some(SessionId::try_from("sid-fictif-1").unwrap()),
                self.0,
            )
            .unwrap()),
            "panne" => Err(ErreurJeton::Indisponible),
            _ => Err(ErreurJeton::Invalide),
        }
    }
}

fn assembler(b: &Banc) -> Assemblage {
    let verificateur = VerificateurFictif::new()
        .avec("jeton-fictif-1", Ok(verifie(b, "jti-pont-1")))
        .avec("jeton-expire", Err(ErreurJeton::Expire))
        .avec("jeton-panne", Err(ErreurJeton::Indisponible));
    let revocations = Arc::new(RevocationsNoyau::new(
        Arc::new(Deconnexions(b.maintenant)),
        b.revocations.clone(),
    ));
    Assemblage {
        service: b.service.clone(),
        lecture: b.lecture.clone(),
        jetons: Arc::new(JetonsNoyau::new(
            Arc::new(verificateur),
            b.habilitations.clone(),
        )),
        horloge: Arc::new(FixedClock::new(b.maintenant)),
        sonde: Arc::new(Pret(true)),
        revocations,
        modules: Vec::new(),
        deploiements: None,
    }
}

fn revocation(logout_token: &str) -> TestRequest {
    TestRequest::post()
        .uri("/v1/revocations")
        .set_form([("logout_token", logout_token)])
}

fn corps(r: &[u8]) -> Value {
    serde_json::from_slice(r).unwrap()
}

// @happy — un jeton vérifié par le noyau dépose son habilitation sous son `jti` et rend son
// émetteur ; la commande est acceptée.
#[actix_web::test]
async fn jeton_du_noyau_accepte_et_habilitation_deposee() {
    let b = Banc::new();
    let a = assembler(&b);
    let e = a.jetons.verifier("jeton-fictif-1").await.unwrap();
    assert_eq!(e.acteur.to_string(), "sujet-fictif-1");
    assert_eq!(e.nature, NatureActeur::Personne);
    assert!(
        b.habilitations
            .lire(&JetonId::try_from("jti-pont-1").unwrap())
            .await
            .unwrap()
            .is_some()
    );
    let (s, _) = envoyer(&a, commande("jeton-fictif-1", &proposer(id(), id()))).await;
    assert_eq!(s, StatusCode::ACCEPTED);
}

// @negative — refus du noyau traduits sans perte ; une panne n'est pas un refus (500, sans
// corps), jamais un 401.
#[actix_web::test]
async fn refus_et_panne_du_noyau() {
    let b = Banc::new();
    let a = assembler(&b);
    assert_eq!(
        a.jetons.verifier("jeton-expire").await.unwrap_err(),
        RefusJeton::Expire
    );
    assert_eq!(
        a.jetons.verifier("inconnu").await.unwrap_err(),
        RefusJeton::Invalide
    );
    assert_eq!(
        a.jetons.verifier("jeton-panne").await.unwrap_err(),
        RefusJeton::Indisponible
    );
    let (s, r) = envoyer(&a, commande("jeton-panne", &proposer(id(), id()))).await;
    assert_eq!(s, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(r.is_empty());
    let (s, r) = envoyer(&a, commande("jeton-expire", &proposer(id(), id()))).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_eq!(corps(&r), json!({ "code": CodeRefus::JetonExpire }));
}

// @happy @security — la déconnexion reçue par `POST /v1/revocations` s'inscrit au registre du
// service : la commande suivante du même jeton est refusée `jeton_revoque`.
#[actix_web::test]
async fn deconnexion_recue_puis_commande_refusee() {
    let b = Banc::new();
    let a = assembler(&b);
    let p = id();
    let (s, _) = envoyer(&a, commande("jeton-fictif-1", &proposer(id(), p))).await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let (s, _) = envoyer(&a, revocation("deconnexion-1")).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(b.revocations.len(), 1);
    let (s, r) = envoyer(&a, commande("jeton-fictif-1", &consentir(id(), p))).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_eq!(corps(&r), json!({ "code": CodeRefus::JetonRevoque }));
}

// @negative @security — une fausse déconnexion ne révoque rien (400) ; la panne du vérificateur
// non plus (500, sans corps).
#[actix_web::test]
async fn fausse_deconnexion_ne_revoque_rien() {
    let b = Banc::new();
    let a = assembler(&b);
    let (s, r) = envoyer(&a, revocation("forgee")).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(corps(&r), json!({ "code": CodeRefus::JetonInvalide }));
    assert_eq!(
        a.revocations.inscrire("panne").await,
        Err(RefusJeton::Indisponible)
    );
    let (s, r) = envoyer(&a, revocation("panne")).await;
    assert_eq!(s, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(r.is_empty());
    assert!(b.revocations.is_empty());
    let (s, _) = envoyer(&a, commande("jeton-fictif-1", &proposer(id(), id()))).await;
    assert_eq!(s, StatusCode::ACCEPTED);
}
