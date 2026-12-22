//! La route des commandes aiguille l'OS d'entité (story E1.1 ; architecture § 4) : le flux 1 du PRD,
//! le statut et le code de chaque refus, et ce que l'associé ne voit pas. Adaptateurs en mémoire du
//! noyau.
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

use std::sync::atomic::Ordering;

use actix_web::http::StatusCode;
use commun::{
    Banc, CONSTITUER, JournalSurMagasin, PROPOSER_RFC, consentir, proposer, proposer_rfc,
};
use kongruenz_contrat as contrat;
use kongruenz_contrat::TypeMessage as T;
use kongruenz_kernel::enveloppe::NatureActeur::{Agent, Personne, Service};
use serde_json::{Value, json};
use uuid::Uuid;

/// La commande est acceptée ; rend son accusé.
async fn acceptee(b: &Banc, jeton: &str, c: &Value) -> contrat::Accuse {
    let (s, a) = b.commande(jeton, c).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{a}");
    serde_json::from_value(a).unwrap()
}

/// Les exemples valides du contrat pour chaque commande de l'entité.
fn exemples_de_commandes() -> Vec<Value> {
    let dossier = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/contrat/exemples/Commande"
    );
    let mut lus: Vec<Value> = std::fs::read_dir(dossier)
        .unwrap()
        .map(|f| f.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("valide-entite")
        })
        .map(|p| serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap())
        .collect();
    lus.sort_by_key(|v| v["type"].to_string());
    let mut types: Vec<_> = lus.iter().map(|v| v["type"].to_string()).collect();
    types.dedup();
    assert_eq!(
        types.len(),
        11,
        "un exemple au moins par commande : {types:?}"
    );
    lus
}

// @happy — flux 1 du PRD § 9 par la route : trois accusés du flux `entite.entite`, rien au journal
// de l'associé, et la chaîne de l'entité vérifiée par la route d'audit existante.
#[actix_web::test]
async fn flux_1_constituer_une_entite_par_la_route() {
    let b = Banc::new();
    let e = Uuid::now_v7();
    let (j1, j2) = (b.fondateur(1).await, b.fondateur(2).await);
    let mut dernier = None;
    for (rang, (jeton, c)) in [
        (&j1, proposer(e, &[1, 2])),
        (&j1, consentir(e)),
        (&j2, consentir(e)),
    ]
    .into_iter()
    .enumerate()
    {
        let a = acceptee(&b, jeton, &c).await;
        assert_eq!(a.flux_type, contrat::FluxType::Entite);
        assert_eq!(a.flux_id.as_str(), e.to_string());
        assert_eq!((a.version.get(), a.doublon), (rang as u64 + 1, false));
        dernier = Some(a.hash_entree);
    }
    assert_eq!(b.ecrites(), (3, 0));
    let (s, v) = b
        .lire(&j1, &format!("/v1/audit/entite.entite/{e}/verification"))
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let v: contrat::Verification = serde_json::from_value(v).unwrap();
    assert_eq!(
        (v.resultat, v.entrees, v.dernier_hash),
        (contrat::ResultatChaine::Intacte, 3, dernier)
    );
}

// @edge — l'aiguillage : l'entité prend ses deux commandes servies, aucun type de l'associé ni
// du déploiement ; une commande de l'associé reste à l'associé.
#[actix_web::test]
async fn seuls_les_types_de_l_entite_sont_pris() {
    assert!(entite_http::prend(T::EntiteProposerConstitution));
    assert!(entite_http::prend(T::EntiteConsentirConstitution));
    for t in T::ASSOCIE.into_iter().chain(T::DEPLOIEMENT) {
        assert!(!entite_http::prend(t), "{t:?}");
    }
    let b = Banc::new();
    let associe = b.jeton(1, Personne, &[PROPOSER_RFC], 300).await;
    let a = acceptee(&b, &associe, &proposer_rfc()).await;
    assert_eq!(a.flux_type, contrat::FluxType::Rfc);
    assert_eq!(b.ecrites(), (0, 1));
}

// @negative @security — SEC-001 (expiré), SEC-019 (acteur dans la charge), SEC-020 (sans écho),
// SEC-021 (discordance) ; table des refus R-1, R-2, R-4 à R-9, R-26 par la route : le statut et le seul
// code du contrat, sans écho, rien d'écrit.
#[actix_web::test]
async fn chaque_refus_a_son_statut_et_son_code() {
    let b = Banc::new();
    let e = Uuid::now_v7();
    let j1 = b.fondateur(1).await;
    let tiers = b.fondateur(9).await;
    let voteur = b.jeton(1, Personne, &["entite:voter"], 300).await;
    let expire = b.jeton(1, Personne, &[CONSTITUER], 0).await;
    acceptee(&b, &j1, &proposer(e, &[1, 2])).await;

    let mut incoherente = proposer(Uuid::now_v7(), &[1, 2]);
    incoherente["charge"]["qualites"] = json!([Uuid::now_v7().to_string()]);
    let mut discordante = consentir(e);
    discordante["charge"] = proposer(Uuid::now_v7(), &[1])["charge"].clone();
    let mut signee = consentir(e);
    signee["charge"]["acteur"] = json!("sujet-fictif-2");

    let inconnu = "fictif.inconnu".to_owned();
    for (cas, jeton, c, statut, code) in [
        ("R-1 inconnu", &inconnu, consentir(e), 401, "jeton_invalide"),
        ("R-1 expiré", &expire, consentir(e), 401, "jeton_expire"),
        ("R-2", &voteur, consentir(e), 403, "hors_portee"),
        ("R-5 discordance", &j1, discordante, 400, "schema_invalide"),
        ("R-5 SEC-019 acteur", &j1, signee, 400, "schema_invalide"),
        ("R-6", &j1, proposer(e, &[1, 2]), 409, "conflit_de_version"),
        ("R-7", &j1, incoherente, 400, "schema_invalide"),
        ("R-8", &j1, consentir(Uuid::now_v7()), 422, "objet_inconnu"),
        ("R-9", &tiers, consentir(e), 403, "sans_titre"),
    ] {
        b.refusee(jeton, &c, statut, code, cas).await;
    }
    b.signataire.coupe.store(true, Ordering::SeqCst);
    b.refusee(&j1, &consentir(e), 503, "signataire_indisponible", "R-26")
        .await;
}

// @security — SEC-014, R-4 : un agent et un service, porteurs de la portée et sous l'identifiant d'un
// fondateur cité, sont refusés par la route sur les deux commandes.
#[actix_web::test]
async fn sec_014_agent_et_service_refuses_par_la_route() {
    let b = Banc::new();
    let e = Uuid::now_v7();
    let j1 = b.fondateur(1).await;
    acceptee(&b, &j1, &proposer(e, &[1])).await;
    for nature in [Agent, Service] {
        let machine = b.jeton(1, nature, &[CONSTITUER], 300).await;
        for c in [proposer(Uuid::now_v7(), &[1]), consentir(e)] {
            b.refusee(
                &machine,
                &c,
                403,
                "acteur_non_humain",
                &format!("{nature:?}"),
            )
            .await;
        }
    }
}

// @negative — avant le branchement : sans le module de l'entité, chacune de ses onze commandes est
// refusée `type_inconnu` et rien n'est écrit. Non-régression, verte dès le rouge : la route refuse
// fermé depuis E0.2, et doit continuer.
#[actix_web::test]
async fn sans_le_module_toute_commande_d_entite_est_refusee() {
    let b = Banc::sans_entite();
    let j1 = b.fondateur(1).await;
    for c in exemples_de_commandes() {
        b.refusee(&j1, &c, 400, "type_inconnu", &c["type"].to_string())
            .await;
    }
}

// @negative — l'entité branchée, les neuf commandes que E1.1 ne sert pas restent refusées
// `type_inconnu`, rien d'écrit ; les deux servies passent.
#[actix_web::test]
async fn commande_d_entite_pas_encore_servie_refusee() {
    let b = Banc::new();
    let e = Uuid::now_v7();
    let j1 = b.fondateur(1).await;
    acceptee(&b, &j1, &proposer(e, &[1])).await;
    acceptee(&b, &j1, &consentir(e)).await;
    for c in exemples_de_commandes() {
        let t = c["type"].as_str().unwrap();
        if !t.ends_with("Constitution") {
            b.refusee(&j1, &c, 400, "type_inconnu", t).await;
        }
    }
}

// @edge — FR-E30, TE-E07, par la route : la vue de l'associé, reconstruite depuis un magasin qui porte
// les faits de l'entité, n'en compte aucun comme refusé et n'en sert aucun.
#[actix_web::test]
async fn vue_de_l_associe_non_affectee_par_l_entite() {
    let b = Banc::new();
    let e = Uuid::now_v7();
    let j1 = b.fondateur(1).await;
    acceptee(&b, &j1, &proposer(e, &[1])).await;
    acceptee(&b, &j1, &consentir(e)).await;
    b.projection
        .reconstruire(&JournalSurMagasin(b.magasin.clone()))
        .await
        .unwrap();
    assert_eq!(b.projection.refus(), 0);
    let associe = b.jeton(2, Personne, &[PROPOSER_RFC], 300).await;
    let (s, page) = b.lire(&associe, "/v1/faits").await;
    assert_eq!(s, StatusCode::OK, "{page}");
    assert_eq!(page["faits"], json!([]), "{page}");
    assert_eq!(page["chaine"]["resultat"], json!("intacte"), "{page}");
}
