//! Story 4.5b contre de vrais services (gate `services`, `harness/run-services.sh`) : le binaire
//! de la tranche branché sur PostgreSQL (rôle applicatif), OpenBao transit et Keycloak, par ses
//! seules variables d'environnement. Ignoré par défaut.
//!
//! Ce qui est prouvé ici : `/pret` passe à 200 quand les trois répondent ; un vrai jeton du
//! royaume est accepté (habilitation relue, portée jugée) ; un jeton forgé est refusé. Story L.3 :
//! le déploiement consenti par la même route, sous de vrais jetons machine, et sa chaîne vérifiée.
//! Story L.3b : la vue des demandes lue par l'exécutant contre PostgreSQL, et reconstruite à
//! l'identique au redémarrage du binaire sur la même base. Les cinq flux de bout en bout sont
//! rejoués dans la grappe (`harness/flux-os.py`).
//! TE-E09 : les courses sous un même message, sur PostgreSQL seul (`services/courses.rs`).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "cible de test : un échec est l'échec voulu du gate"
)]

#[path = "services/courses.rs"]
mod courses;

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
    jeton_par(
        kc,
        &format!(
            "grant_type=password&client_id=kz-essai&username=associe-fictif&password={}&scope=openid",
            var("KZ_KC_MDP")
        ),
    )
    .await
}

/// Un jeton du royaume `kz-essai`, demandé par le formulaire `corps`.
async fn jeton_par(kc: &str, corps: &str) -> String {
    let r = reqwest::Client::new()
        .post(format!(
            "{kc}/realms/kz-essai/protocol/openid-connect/token"
        ))
        .header("content-type", "application/x-www-form-urlencoded")
        .body(corps.to_owned())
        .send()
        .await
        .unwrap();
    let statut = r.status();
    let v: Value = serde_json::from_slice(&r.bytes().await.unwrap()).unwrap_or(Value::Null);
    // Le refus de Keycloak ne dit que son code et sa raison, jamais un secret.
    assert!(
        statut.is_success(),
        "jeton : {statut} {} {}",
        v["error"],
        v["error_description"]
    );
    v["access_token"].as_str().unwrap().to_owned()
}

/// Un jeton machine (story L.3) : identifiants du client, portées optionnelles `portees`.
async fn jeton_machine(kc: &str, client: &str, secret: &str, portees: &str) -> String {
    jeton_par(
        kc,
        &if portees.is_empty() {
            format!("grant_type=client_credentials&client_id={client}&client_secret={secret}")
        } else {
            format!(
                "grant_type=client_credentials&client_id={client}&client_secret={secret}&scope={portees}"
            )
        },
    )
    .await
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

/// Lance le binaire branché sur les trois services et attend `/pret` ; rend la garde du processus
/// et l'adresse de l'OS.
async fn lancer(kc: &str) -> (Garde, String) {
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let os = format!("http://127.0.0.1:{port}");
    let garde = Garde(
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
    (garde, os)
}

// @happy @security — branché sur les trois services : prêt ; un vrai jeton passe la
// vérification et l'habilitation (le refus vient du domaine ou de la portée, pas du jeton) ; un
// jeton forgé est refusé.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn binaire_branche_sur_les_services() {
    let kc = var("KZ_KC_ADRESSE");
    let (_garde, os) = lancer(&kc).await;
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

/// `GET /v1/deploiements/<demande>` portant `jeton` : statut et corps.
async fn lire_deploiement(os: &str, jeton: &str, demande: &str) -> (u16, Value) {
    let r = reqwest::Client::new()
        .get(format!("{os}/v1/deploiements/{demande}"))
        .bearer_auth(jeton)
        .send()
        .await
        .unwrap();
    let s = r.status().as_u16();
    let b = r.bytes().await.unwrap();
    (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

/// La vue d'une demande, sans l'instant de sa dernière vérification (qui change à chaque lecture).
fn sans_instant(mut v: Value) -> Value {
    v["chaine"]
        .as_object_mut()
        .unwrap()
        .remove("derniere_verification");
    v
}

fn cible(demande: &str) -> Value {
    json!({ "demande_id": demande, "application": "taginy",
        "revision": "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39", "environnement": "dev",
        "substrat": "poste-k3d" })
}

fn deploiement(type_: &str, charge: &Value) -> Value {
    json!({ "message_id": Uuid::now_v7().to_string(), "type": type_, "version": 1,
        "charge": charge })
}

// @happy @security — story L.3 contre les trois services : les commandes du déploiement passent
// par la route des commandes du binaire, sous de vrais jetons du royaume (agent demandeur et
// exécutant par jetons machine, personne par son jeton), signées par OpenBao et écrites dans le
// magasin d'audit PostgreSQL. Un agent muni de la portée d'autorisation est refusé
// `acteur_non_humain` ; la chaîne de la demande est vérifiée par la route, intacte, trois entrées.
// Un `message_id` déjà traité par le déploiement et repris vers l'associé, par une autre personne et pour
// un autre acte, reçoit `conflit_de_version` (SEC-011 ; lecture par l'équipe du choix du PO du
// 2026-12-29, PO informé ; auparavant l'accusé de la demande, attente-l3, L3-4). Le renvoi de la demande par son agent reste un doublon.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn deploiement_branche_sur_les_services() {
    let kc = var("KZ_KC_ADRESSE");
    let (garde, os) = lancer(&kc).await;
    let agent = jeton_machine(&kc, "kz-agent-deploiement", &var("KZ_KC_SECRET_AGENT"), "").await;
    let agent_abusif = jeton_machine(
        &kc,
        "kz-agent-deploiement",
        &var("KZ_KC_SECRET_AGENT"),
        "deploiement:autoriser:dev",
    )
    .await;
    let executant = jeton_machine(
        &kc,
        "kz-executant-deploiement",
        &var("KZ_KC_SECRET_EXECUTANT"),
        "",
    )
    .await;
    let personne = jeton_par(
        &kc,
        &format!(
            "grant_type=password&client_id=kz-essai&username=associe-fictif&password={}&scope=openid%20deploiement:autoriser:dev",
            var("KZ_KC_MDP")
        ),
    )
    .await;
    let demande = Uuid::now_v7().to_string();

    let demander = deploiement("deploiement.demande.Demander", &cible(&demande));
    let (s, a1) = commande(&os, &agent, &demander).await;
    assert_eq!(s, 202, "{a1}");
    assert_eq!(a1["flux_type"], json!("deploiement.demande"));
    assert_eq!(a1["version"], json!(1));

    let mut charge = cible(&demande);
    charge["autorisation"] = json!("autoriser");
    let autoriser = deploiement("deploiement.demande.Autoriser", &charge);
    assert_eq!(
        commande(&os, &agent_abusif, &autoriser).await,
        (403, json!({ "code": "acteur_non_humain" }))
    );
    let (s, a2) = commande(&os, &personne, &autoriser).await;
    assert_eq!(s, 202, "{a2}");
    assert_eq!(a2["version"], json!(2));

    autorisation_lue_par_l_executant(&os, &executant, &demande, &a2).await;

    let constater = deploiement(
        "deploiement.demande.ConstaterApplication",
        &json!({ "demande_id": demande, "revision": "3f2a9c1e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39",
            "substrat": "poste-k3d" }),
    );
    let (s, a3) = commande(&os, &executant, &constater).await;
    assert_eq!(s, 202, "{a3}");
    assert_eq!(a3["version"], json!(3));

    let reponse = reqwest::Client::new()
        .get(format!(
            "{os}/v1/audit/deploiement.demande/{demande}/verification"
        ))
        .bearer_auth(&personne)
        .send()
        .await
        .unwrap();
    assert_eq!(reponse.status().as_u16(), 200);
    let verification: Value = serde_json::from_slice(&reponse.bytes().await.unwrap()).unwrap();
    assert_eq!(verification["resultat"], json!("intacte"), "{verification}");
    assert_eq!(verification["entrees"], json!(3), "{verification}");
    assert_eq!(
        verification["dernier_hash"], a3["hash_entree"],
        "{verification}"
    );

    // Même `message_id` que la demande, rejoué comme un consentement de l'associé.
    let rejoue = json!({ "message_id": demander["message_id"], "type": "associe.rfc.Consentir",
        "version": 1, "charge": { "proposition_id": Uuid::now_v7().to_string(),
        "consentement": "consentir" } });
    assert_eq!(
        commande(&os, &personne, &rejoue).await,
        (409, json!({ "code": "conflit_de_version" }))
    );

    let (s, accuse) = commande(&os, &agent, &demander).await;
    assert_eq!(s, 202, "{accuse}");
    assert_eq!(accuse["doublon"], json!(true));
    assert_eq!(accuse["fait_id"], a1["fait_id"]);
    assert_eq!(accuse["flux_type"], json!("deploiement.demande"));

    vue_reconstruite_au_redemarrage(&kc, garde, &os, &executant, &demande).await;
}

/// Story L.3b : l'exécutant lit la demande autorisée, avec la cible du fait `Autorisee` et son
/// hachage d'entrée, celui de l'accusé `a2` de l'autorisation.
async fn autorisation_lue_par_l_executant(os: &str, executant: &str, demande: &str, a2: &Value) {
    let (s, vue) = lire_deploiement(os, executant, demande).await;
    assert_eq!(s, 200, "{vue}");
    assert_eq!(vue["etat"], json!("autorisee"), "{vue}");
    let mut attendue = cible(demande);
    attendue.as_object_mut().unwrap().remove("demande_id");
    assert_eq!(vue["autorisation"]["cible"], attendue, "{vue}");
    assert_eq!(vue["autorisation"]["version"], json!(2), "{vue}");
    assert_eq!(
        vue["autorisation"]["hash_entree"], a2["hash_entree"],
        "{vue}"
    );
    assert_eq!(vue["chaine"]["resultat"], json!("intacte"), "{vue}");
}

/// Story L.3b : après le constat, la vue dit `appliquee` ; le binaire arrêté puis relancé sur la
/// même base reconstruit la vue à l'identique (au seul instant de vérification près).
async fn vue_reconstruite_au_redemarrage(
    kc: &str,
    garde: Garde,
    os: &str,
    executant: &str,
    demande: &str,
) {
    let (s, avant) = lire_deploiement(os, executant, demande).await;
    assert_eq!(s, 200, "{avant}");
    assert_eq!(avant["etat"], json!("appliquee"), "{avant}");
    assert_eq!(avant["version"], json!(3), "{avant}");
    drop(garde);
    let (_garde, os) = lancer(kc).await;
    let executant = jeton_machine(
        kc,
        "kz-executant-deploiement",
        &var("KZ_KC_SECRET_EXECUTANT"),
        "",
    )
    .await;
    let (s, apres) = lire_deploiement(&os, &executant, demande).await;
    assert_eq!(s, 200, "{apres}");
    assert_eq!(sans_instant(apres), sans_instant(avant));
    assert_eq!(
        lire_deploiement(&os, &executant, &Uuid::now_v7().to_string()).await,
        (404, json!({ "code": "objet_inconnu" }))
    );
}

// @happy @security — TE-E08 (story E1.1, SEC-014) : l'OS d'entité est monté au binaire. Ses commandes
// arrivent à ses cas d'usage, sous les habilitations déposées par la vérification du jeton : une
// personne sans la portée reçoit `hors_portee`, un agent `acteur_non_humain`. Non monté, l'associé
// répondrait `type_inconnu` ; monté sur d'autres habilitations, `jeton_absent`. Une commande que
// ni E1.1, ni E3.1, ni E3.2 ne sert reste `type_inconnu`. Le royaume d'essai n'accorde pas encore les portées `entite:*`
// (story E5.2) : la constitution acceptée contre les vrais services se joue là.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn entite_branchee_sur_les_services() {
    let kc = var("KZ_KC_ADRESSE");
    let (_garde, os) = lancer(&kc).await;
    let personne = jeton(&kc).await;
    let agent = jeton_machine(&kc, "kz-agent-deploiement", &var("KZ_KC_SECRET_AGENT"), "").await;
    let id = || Uuid::now_v7().to_string();
    let entite = |type_: &str, charge: &Value| json!({ "message_id": id(), "type": type_, "version": 1, "charge": charge });
    let proposer = entite(
        "entite.entite.ProposerConstitution",
        &json!({ "entite_id": id(), "forme": { "pays": "be", "type": "asbl" }, "plafond": 3,
            "fondateurs": ["sujet-fictif-1"],
            "organes": { "assemblee_generale": id(), "organe_administration": id() },
            "organe_designe": "organe_administration", "qualites": [id()],
            "administrateurs_initiaux": [] }),
    );
    let consentir = entite(
        "entite.entite.ConsentirConstitution",
        &json!({ "entite_id": id(), "consentement": "consentir_constitution" }),
    );
    let titre = || json!({ "type": "mandat", "id": id() });
    let decider = entite(
        "entite.entite.ProposerDecision",
        &json!({ "entite_id": id(), "decision_id": id(), "organe_id": id(), "titre": titre(),
            "objet": { "type": "clore_mandat", "mandat_id": id() } }),
    );
    let voter = entite(
        "entite.entite.Voter",
        &json!({ "entite_id": id(), "decision_id": id(), "titre": titre(), "voix": "pour" }),
    );
    let constater = entite(
        "entite.entite.ConstaterResultat",
        &json!({ "entite_id": id(), "decision_id": id(), "titre": titre(),
            "resultat": "adoptee" }),
    );
    for c in [&proposer, &consentir, &decider, &voter, &constater] {
        assert_eq!(
            commande(&os, &personne, c).await,
            (403, json!({ "code": "hors_portee" }))
        );
        assert_eq!(
            commande(&os, &agent, c).await,
            (403, json!({ "code": "acteur_non_humain" }))
        );
    }
    let retirer = entite(
        "entite.entite.RetirerMembre",
        &json!({ "entite_id": id(), "decision_id": id(), "titre": titre(), "qualite_id": id() }),
    );
    assert_eq!(
        commande(&os, &personne, &retirer).await,
        (400, json!({ "code": "type_inconnu" }))
    );
}
