//! La route des commandes aiguille le déploiement consenti (ADR-019, story L.3) : une commande du
//! déploiement ne passe jamais par l'associé, une commande de l'associé jamais par le déploiement ;
//! le refus d'un agent qui autorise et la vérification de la chaîne d'une demande, par la route.
//! Adaptateurs en mémoire du noyau ; les mêmes, réels, sont joués par le gate `services`
//! (`apps/kongruenz-monolith/tests/services.rs`).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]
#![allow(
    clippy::future_not_send,
    reason = "le service de test d'actix-web tourne sur le fil du test : ses types ne sont pas Send"
)]

mod commun;

use actix_web::http::StatusCode;
use commun::{
    Banc, DEMANDER, PRODUCTION, PROPOSER, RENDRE_COMPTE, autoriser, constater_application,
    demander, proposer,
};
use kongruenz_contrat as contrat;
use kongruenz_kernel::enveloppe::NatureActeur::{Agent, Personne, Service};
use serde_json::json;
use uuid::Uuid;

// @happy — une commande du déploiement déposée sur la route des commandes va au déploiement :
// accusé du flux `deploiement.demande`, une entrée au magasin du noyau, rien au journal de
// l'associé.
#[actix_web::test]
async fn commande_de_deploiement_aiguillee_vers_le_deploiement() {
    let b = Banc::new();
    let d = Uuid::now_v7();
    let agent = b.jeton("agent", Agent, "agent", &[DEMANDER]).await;
    let (s, a) = b.commande(&agent, &demander(d)).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{a}");
    let a: contrat::Accuse = serde_json::from_value(a).unwrap();
    assert_eq!(a.flux_type, contrat::FluxType::DeploiementDemande);
    assert_eq!(a.flux_id.as_str(), d.to_string());
    assert_eq!(a.version.get(), 1);
    assert_eq!(b.entrees(d).await, 1);
    assert!(b.journal.is_empty(), "rien ne passe par l'associé");
}

// @security — une commande de l'associé reste à l'associé : accusé du flux `associe.rfc`, rien au
// magasin du déploiement.
#[actix_web::test]
async fn commande_de_l_associe_reste_a_l_associe() {
    let b = Banc::new();
    let p = Uuid::now_v7();
    let associe = b.jeton("1", Personne, "associe", &[PROPOSER]).await;
    let (s, a) = b.commande(&associe, &proposer(p)).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{a}");
    assert_eq!(a["flux_type"], json!("associe.rfc"));
    assert_eq!(a["flux_id"], json!(p.to_string()));
    assert_eq!(b.journal.len(), 1);
    assert_eq!(b.entrees(p).await, 0);
}

// @negative @security — sans le module du déploiement, l'associé refuse ses commandes
// (`type_inconnu`) et n'écrit rien : la route refuse fermé.
#[actix_web::test]
async fn sans_le_module_le_deploiement_est_refuse_sans_ecrire() {
    let b = Banc::sans_deploiement();
    let d = Uuid::now_v7();
    let agent = b.jeton("agent", Agent, "agent", &[DEMANDER]).await;
    let (s, r) = b.commande(&agent, &demander(d)).await;
    assert_eq!(
        (s, r),
        (StatusCode::BAD_REQUEST, json!({ "code": "type_inconnu" }))
    );
    assert_eq!(b.entrees(d).await, 0);
    assert!(b.journal.is_empty());
}

// @security — ADR-019 § 2 par la route : un agent, même muni de la portée d'autorisation de
// l'environnement, n'autorise pas ; refus `acteur_non_humain` sans écho, rien n'est écrit, la
// demande reste une proposition.
#[actix_web::test]
async fn agent_qui_autorise_refuse_par_la_route() {
    let b = Banc::new();
    let d = Uuid::now_v7();
    let agent = b
        .jeton("agent", Agent, "agent", &[DEMANDER, PRODUCTION])
        .await;
    assert_eq!(
        b.commande(&agent, &demander(d)).await.0,
        StatusCode::ACCEPTED
    );
    let (s, r) = b.commande(&agent, &autoriser(d)).await;
    assert_eq!(
        (s, r),
        (
            StatusCode::FORBIDDEN,
            json!({ "code": "acteur_non_humain" })
        )
    );
    assert_eq!(b.entrees(d).await, 1);
}

// @happy @security — le circuit d'ADR-019 par la route, puis la vérification de la chaîne de la
// demande par `GET /v1/audit/deploiement.demande/{id}/verification` (attente-l1, L1-6) : intacte,
// trois entrées, dernier hachage celui du dernier accusé.
#[actix_web::test]
async fn chaine_de_la_demande_verifiee_par_la_route() {
    let b = Banc::new();
    let d = Uuid::now_v7();
    let agent = b.jeton("agent", Agent, "agent", &[DEMANDER]).await;
    let personne = b.jeton("1", Personne, "associe", &[PRODUCTION]).await;
    let executant = b
        .jeton("executant", Service, "executant", &[RENDRE_COMPTE])
        .await;
    assert_eq!(
        b.commande(&agent, &demander(d)).await.0,
        StatusCode::ACCEPTED
    );
    assert_eq!(
        b.commande(&personne, &autoriser(d)).await.0,
        StatusCode::ACCEPTED
    );
    let (s, a3) = b.commande(&executant, &constater_application(d)).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{a3}");
    assert_eq!(a3["version"], json!(3));

    let (s, v) = b.verification(&personne, d).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let v: contrat::Verification = serde_json::from_value(v).unwrap();
    assert_eq!(v.flux_type, contrat::FluxType::DeploiementDemande);
    assert_eq!(v.resultat, contrat::ResultatChaine::Intacte);
    assert_eq!(v.entrees, 3);
    assert_eq!(
        v.dernier_hash.map(|h| h.as_str().to_owned()),
        a3["hash_entree"].as_str().map(str::to_owned)
    );
    assert!(v.rupture.is_none());
}
