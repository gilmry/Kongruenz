//! Story 4.5b contre de vrais services (gate `services`, `harness/run-services.sh`) : le binaire
//! de la tranche branché sur PostgreSQL (rôle applicatif), OpenBao transit et Keycloak, par ses
//! seules variables d'environnement. Ignoré par défaut.
//!
//! Ce qui est prouvé ici : `/pret` passe à 200 quand les trois répondent ; un vrai jeton du
//! royaume est accepté (habilitation relue, portée jugée) ; un jeton forgé est refusé. Les cinq
//! flux de bout en bout sont rejoués dans la grappe (`harness/flux-os.py`).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "cible de test : un échec est l'échec voulu du gate"
)]

use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use uuid::Uuid;

struct Garde(Child);

impl Drop for Garde {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn var(n: &str) -> String {
    assert!(
        std::env::var_os("KZ_SERVICES").is_some(),
        "KZ_SERVICES absent : jouer par harness/run-services.sh"
    );
    std::env::var(n).unwrap_or_else(|_| panic!("{n} absent"))
}

async fn jeton(kc: &str) -> String {
    let corps = format!(
        "grant_type=password&client_id=kz-essai&username=associe-fictif&password={}&scope=openid",
        var("KZ_KC_MDP")
    );
    let r = reqwest::Client::new()
        .post(format!(
            "{kc}/realms/kz-essai/protocol/openid-connect/token"
        ))
        .header("content-type", "application/x-www-form-urlencoded")
        .body(corps)
        .send()
        .await
        .unwrap();
    assert!(r.status().is_success(), "jeton : {}", r.status());
    let v: Value = serde_json::from_slice(&r.bytes().await.unwrap()).unwrap();
    v["access_token"].as_str().unwrap().to_owned()
}

async fn commande(os: &str, jeton: &str, corps: &Value) -> (u16, Value) {
    let r = reqwest::Client::new()
        .post(format!("{os}/v1/commandes"))
        .bearer_auth(jeton)
        .header("content-type", "application/json")
        .body(serde_json::to_vec(corps).unwrap())
        .send()
        .await
        .unwrap();
    let s = r.status().as_u16();
    let b = r.bytes().await.unwrap();
    (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

// @happy @security — branché sur les trois services : prêt ; un vrai jeton passe la
// vérification et l'habilitation (le refus vient du domaine ou de la portée, pas du jeton) ; un
// jeton forgé est refusé.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn binaire_branche_sur_les_services() {
    let kc = var("KZ_KC_ADRESSE");
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let os = format!("http://127.0.0.1:{port}");
    let _garde = Garde(
        Command::new(env!("CARGO_BIN_EXE_kongruenz-monolith"))
            .env("KZ_ECOUTE", format!("127.0.0.1:{port}"))
            .env("KZ_BASE_URL", var("KZ_PG_APP"))
            .env("KZ_BAO_ADRESSE", var("KZ_BAO_ADRESSE"))
            .env("KZ_BAO_JETON", var("KZ_BAO_JETON"))
            .env("KZ_BAO_CLE", "kz-audit")
            .env("KZ_KC_EMETTEUR", format!("{kc}/realms/kz-essai"))
            .env(
                "KZ_KC_JWKS",
                format!("{kc}/realms/kz-essai/protocol/openid-connect/certs"),
            )
            .env("KZ_KC_AUDIENCES_DECONNEXION", "kz-essai")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let client = reqwest::Client::new();
    let debut = Instant::now();
    loop {
        let r = client.get(format!("{os}/pret")).send().await;
        if r.is_ok_and(|r| r.status().as_u16() == 200) {
            break;
        }
        assert!(
            debut.elapsed() < Duration::from_secs(60),
            "/pret jamais 200"
        );
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    let j = jeton(&kc).await;
    let p = Uuid::now_v7().to_string();
    // Portée `associe.rfc.consentir` seule (royaume de test) : consentir à une proposition
    // inconnue est refusé par le domaine, donc le jeton a passé.
    let consentir = json!({ "message_id": Uuid::now_v7().to_string(), "type": "associe.rfc.Consentir",
        "version": 1, "charge": { "proposition_id": p, "consentement": "consentir" } });
    assert_eq!(
        commande(&os, &j, &consentir).await,
        (422, json!({ "code": "objet_inconnu" }))
    );
    let proposer = json!({ "message_id": Uuid::now_v7().to_string(), "type": "associe.rfc.Proposer",
        "version": 1, "charge": { "proposition_id": p,
        "sujet": { "espace": "doctrine", "identifiant": "doctrine-fictive-1" } } });
    assert_eq!(
        commande(&os, &j, &proposer).await,
        (403, json!({ "code": "hors_portee" }))
    );
    let forge = format!("{}x", &j[..j.len() - 1]);
    assert_eq!(
        commande(&os, &forge, &consentir).await.0,
        401,
        "jeton forgé"
    );
}
