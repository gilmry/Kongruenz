//! Story 2.3 (B-9, B-10) : révocations et schémas servis ; « les routes du contrat existent et
//! répondent », rejoué sur chaque route d'`openapi.yaml`.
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
use associe_http::absents::RevocationsAbsentes;
use commun::*;
use commun_http::*;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::enveloppe::NatureActeur;
use serde_json::{Value, json};

fn refus(r: &[u8]) -> Value {
    serde_json::from_slice(r).unwrap()
}

fn formulaire(corps: &str) -> TestRequest {
    TestRequest::post()
        .uri("/v1/revocations")
        .insert_header(("Content-Type", "application/x-www-form-urlencoded"))
        .set_payload(corps.to_owned())
}

// @happy et @negative — une révocation reçue est inscrite : le jeton désigné est ensuite refusé
// `jeton_revoque`. Un `logout_token` refusé, un champ inconnu, un corps qui n'est pas un
// formulaire, un jeton au-delà de la borne : 400, rien n'est inscrit ; sans port, tout est refusé.
#[actix_web::test]
async fn revocation_inscrite_puis_jeton_refuse() {
    let b = Banc::avec_vue();
    let jetons = Arc::new(Jetons::default());
    let mut a = assemblage(&b, jetons.clone());
    let j = jetons.emettre(&b.emetteur(1, NatureActeur::Personne).await);
    let autre = jetons.emettre(&b.emetteur(2, NatureActeur::Personne).await);

    for (corps, code) in [
        (
            "logout_token=fictif.inconnu".to_owned(),
            CodeRefus::JetonInvalide,
        ),
        (
            format!("logout_token={j}&commentaire=x"),
            CodeRefus::SchemaInvalide,
        ),
        ("logout_token=".to_owned(), CodeRefus::SchemaInvalide),
        (
            format!("logout_token={}", "a".repeat(8193)),
            CodeRefus::SchemaInvalide,
        ),
    ] {
        let (s, r) = envoyer(&a, formulaire(&corps)).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{corps:.40}");
        assert_eq!(refus(&r), json!({ "code": code }), "{corps:.40}");
        assert!(!String::from_utf8_lossy(&r).contains(&j));
    }
    let (s, _) = envoyer(
        &a,
        TestRequest::post()
            .uri("/v1/revocations")
            .set_json(json!({ "logout_token": j })),
    )
    .await;
    assert_eq!(
        s,
        StatusCode::BAD_REQUEST,
        "un corps JSON n'est pas un formulaire"
    );
    // Rien n'a été inscrit : le jeton sert encore.
    assert_eq!(
        envoyer(&a, commande(&j, &proposer(id(), id()))).await.0,
        StatusCode::ACCEPTED
    );

    let (s, r) = envoyer(&a, formulaire(&format!("logout_token={j}"))).await;
    assert_eq!(s, StatusCode::OK);
    assert!(r.is_empty());
    let (s, r) = envoyer(&a, commande(&j, &proposer(id(), id()))).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_eq!(refus(&r), json!({ "code": "jeton_revoque" }));
    // Un autre jeton n'est pas touché.
    assert_eq!(
        envoyer(&a, commande(&autre, &proposer(id(), id()))).await.0,
        StatusCode::ACCEPTED
    );

    a.revocations = Arc::new(RevocationsAbsentes);
    let (s, r) = envoyer(&a, formulaire(&format!("logout_token={autre}"))).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(refus(&r), json!({ "code": "jeton_invalide" }));
    assert_eq!(
        envoyer(&a, commande(&autre, &proposer(id(), id()))).await.0,
        StatusCode::ACCEPTED
    );
}

fn schema_du_depot(nom: &str) -> String {
    let racine = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../docs/contrat/schemas");
    std::fs::read_to_string(format!("{racine}/{nom}.1.json")).unwrap()
}

// @happy — le schéma d'une commande et d'un événement est servi, identique au fichier généré.
#[actix_web::test]
async fn schemas_servis_tels_que_generes() {
    let b = Banc::new();
    let a = assemblage(&b, Arc::new(Jetons::default()));
    for (t, nom) in [
        ("associe.rfc.Proposer", "Commande"),
        ("associe.conflit.DeciderEscalade", "Commande"),
        ("associe.rfc.Proposee", "Fait"),
        ("associe.conflit.EscaladeDecidee", "Fait"),
    ] {
        let req = TestRequest::get().uri(&format!("/v1/schemas/{t}/1"));
        let donnees = actix_web::web::Data::new(a.clone());
        let app = actix_web::test::init_service(
            actix_web::App::new().configure(move |c| associe_http::configurer(c, donnees)),
        )
        .await;
        let r = actix_web::test::call_service(&app, req.to_request()).await;
        assert_eq!(r.status(), StatusCode::OK, "{t}");
        assert_eq!(
            r.headers().get("content-type").unwrap(),
            "application/schema+json",
            "{t}"
        );
        let corps = actix_web::test::read_body(r).await;
        assert_eq!(
            String::from_utf8(corps.to_vec()).unwrap(),
            schema_du_depot(nom),
            "{t}"
        );
    }
}

// @negative et @security — type ou version inconnus : 404 `type_inconnu`. Aucun chemin de
// fichier ne vient de la requête : `..`, encodé ou non, ne sort jamais un fichier du dépôt.
#[actix_web::test]
async fn schema_inconnu_et_traversee_refuses() {
    let b = Banc::new();
    let a = assemblage(&b, Arc::new(Jetons::default()));
    for uri in [
        "/v1/schemas/associe.rfc.Supprimer/1",
        "/v1/schemas/associe.rfc.Proposer/2",
        "/v1/schemas/associe.rfc.Proposer/0",
        "/v1/schemas/associe.rfc.Proposer/un",
        "/v1/schemas/Commande/1",
        "/v1/schemas/..%2F..%2F..%2FCargo.toml/1",
        "/v1/schemas/..%2Fschemas%2FCommande.1.json/1",
        "/v1/schemas/%2E%2E/1",
        "/v1/schemas/associe.rfc.Proposer/..%2F..%2FCargo.toml",
    ] {
        let (s, r) = envoyer(&a, TestRequest::get().uri(uri)).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(refus(&r), json!({ "code": "type_inconnu" }), "{uri}");
    }
    for uri in [
        "/v1/schemas/../../Cargo.toml/1",
        "/v1/schemas/associe.rfc.Proposer/1/../../../../Cargo.toml",
        "/v1/schemas/../../../../etc/passwd",
    ] {
        let (s, r) = envoyer(&a, TestRequest::get().uri(uri)).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{uri}");
        let texte = String::from_utf8_lossy(&r);
        assert!(
            !texte.contains("[workspace]")
                && !texte.contains("root:")
                && !texte.contains("$schema"),
            "{uri} sort un fichier"
        );
    }
}

/// Une route du contrat : méthode, chemin, statuts déclarés.
#[derive(Debug)]
struct Route {
    methode: String,
    chemin: String,
    statuts: Vec<u16>,
}

/// Les routes d'`openapi.yaml`, lues ligne à ligne (indentation fixe du contrat).
fn routes_du_contrat() -> Vec<Route> {
    let texte = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/contrat/openapi.yaml"
    ))
    .unwrap();
    let mut routes: Vec<Route> = Vec::new();
    let mut chemin = None::<String>;
    let mut dans_paths = false;
    for l in texte.lines() {
        if l == "paths:" {
            dans_paths = true;
            continue;
        }
        if dans_paths && !l.starts_with(' ') && !l.is_empty() {
            break;
        }
        if let Some(c) = l.strip_prefix("  /") {
            chemin = Some(format!("/{}", c.trim_end_matches(':')));
        } else if let Some(m) = l.strip_prefix("    ").and_then(|m| m.strip_suffix(':'))
            && ["get", "post", "put", "delete", "patch"].contains(&m)
        {
            routes.push(Route {
                methode: m.to_owned(),
                chemin: chemin.clone().unwrap(),
                statuts: Vec::new(),
            });
        } else if let Some(s) = l.strip_prefix("        '").and_then(|s| s.get(..3))
            && let Ok(s) = s.parse()
        {
            routes.last_mut().unwrap().statuts.push(s);
        }
    }
    routes
}

// @happy — « les routes du contrat existent et répondent » : chaque route d'`openapi.yaml`, avec
// et sans jeton, répond par un statut que le contrat lui déclare ; un 404 y porte un `Refus`
// (ce n'est jamais une route absente).
#[actix_web::test]
async fn chaque_route_du_contrat_existe_et_repond() {
    let b = Banc::avec_vue();
    let jetons = Arc::new(Jetons::default());
    let a = assemblage(&b, jetons.clone());
    let e = b.emetteur(1, NatureActeur::Personne).await;
    let j = jetons.emettre(&e);
    let p = id();
    b.executer(proposer(id(), p), &e).await.unwrap();
    let routes = routes_du_contrat();
    assert_eq!(routes.len(), 8, "{routes:?}");
    for r in &routes {
        assert!(!r.statuts.is_empty(), "{r:?}");
        let uri = r
            .chemin
            .replace("{flux_type}", "associe.rfc")
            .replace("{flux_id}", &p.to_string())
            .replace("{demande_id}", &p.to_string())
            .replace("{type}", "associe.rfc.Proposer")
            .replace("{version}", "1");
        for avec_jeton in [false, true] {
            assert!(["get", "post"].contains(&r.methode.as_str()), "{r:?}");
            let mut req = if r.methode == "get" {
                TestRequest::get()
            } else {
                TestRequest::post()
            }
            .uri(&uri);
            if avec_jeton {
                req = req.insert_header(("Authorization", format!("Bearer {j}")));
            }
            let (s, corps) = envoyer(&a, req).await;
            assert!(
                r.statuts.contains(&s.as_u16()),
                "{} {uri} ({avec_jeton}) : {s} hors de {:?}",
                r.methode,
                r.statuts
            );
            if s == StatusCode::NOT_FOUND {
                valider("Refus", &refus(&corps));
            }
        }
    }
}
