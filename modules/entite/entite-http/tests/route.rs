//! La route des commandes aiguille l'OS d'entité (stories E1.1, E3.1 et E3.2 ; architecture § 4) : le flux 1 du PRD,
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
    Banc, CONSTITUER, JournalSurMagasin, PROPOSER_RFC, consentir, constater, proposer,
    proposer_decision, proposer_rfc, voter,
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

// @edge — l'aiguillage : l'entité prend ses cinq commandes servies, aucun type de l'associé ni
// du déploiement ; une commande de l'associé reste à l'associé.
#[actix_web::test]
async fn seuls_les_types_de_l_entite_sont_pris() {
    assert!(entite_http::prend(T::EntiteProposerConstitution));
    assert!(entite_http::prend(T::EntiteConsentirConstitution));
    assert!(entite_http::prend(T::EntiteProposerDecision));
    assert!(entite_http::prend(T::EntiteVoter));
    for t in T::ASSOCIE.into_iter().chain(T::DEPLOIEMENT) {
        assert!(!entite_http::prend(t), "{t:?}");
    }
    let b = Banc::new();
    let associe = b.jeton(1, Personne, &[PROPOSER_RFC], 300).await;
    let a = acceptee(&b, &associe, &proposer_rfc()).await;
    assert_eq!(a.flux_type, contrat::FluxType::Rfc);
    assert_eq!(b.ecrites(), (0, 1));
    assert!(entite_http::prend(T::EntiteConstaterResultat));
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

/// Les commandes de l'entité qu'aucune story n'a encore servies.
const PAS_ENCORE_SERVIES: [&str; 6] = [
    "entite.entite.AdmettreMembre",
    "entite.entite.CloreMandat",
    "entite.entite.DurcirPlafond",
    "entite.entite.OuvrirMandat",
    "entite.entite.ReecrireForme",
    "entite.entite.RetirerMembre",
];

// @negative — l'entité branchée, les six commandes que ni E1.1, ni E3.1, ni E3.2 ne servent restent refusées
// `type_inconnu`, rien d'écrit ; les deux de E1.1 passent, celles de E3.1 et E3.2 ont leurs propres tests.
#[actix_web::test]
async fn commande_d_entite_pas_encore_servie_refusee() {
    let b = Banc::new();
    let e = Uuid::now_v7();
    let j1 = b.fondateur(1).await;
    acceptee(&b, &j1, &proposer(e, &[1])).await;
    acceptee(&b, &j1, &consentir(e)).await;
    let mut vues = std::collections::BTreeSet::new();
    for c in exemples_de_commandes() {
        let t = c["type"].as_str().unwrap();
        if PAS_ENCORE_SERVIES.contains(&t) {
            b.refusee(&j1, &c, 400, "type_inconnu", t).await;
            vues.insert(t.to_owned());
        }
    }
    assert_eq!(vues.len(), PAS_ENCORE_SERVIES.len());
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

const PORTEES_DE_DECISION: &[&str] = &["entite:proposer", "entite:voter"];

/// Une entité constituée par la route : 1 et 2 membres, 1 administrateur. Rend son identifiant et la
/// charge de sa proposition.
async fn constituee(b: &Banc) -> (Uuid, Value) {
    let e = Uuid::now_v7();
    let c = proposer(e, &[1, 2]);
    let (j1, j2) = (b.fondateur(1).await, b.fondateur(2).await);
    acceptee(b, &j1, &c).await;
    acceptee(b, &j1, &consentir(e)).await;
    acceptee(b, &j2, &consentir(e)).await;
    (e, c["charge"].clone())
}

/// La qualité de membre de `n`, comme titre.
fn membre(charge: &Value, n: usize) -> Value {
    json!({ "type": "qualite_de_membre", "id": charge["qualites"][n - 1] })
}

// @happy — E3.1 par la route : 1 propose à l'assemblée générale, 1 et 2 votent : trois accusés du flux de
// l'entité, à la suite de sa constitution, et la chaîne vérifiée par la route d'audit.
#[actix_web::test]
async fn proposer_et_voter_par_la_route() {
    let b = Banc::new();
    let (e, charge) = constituee(&b).await;
    let j1 = b.jeton(1, Personne, PORTEES_DE_DECISION, 300).await;
    let j2 = b.jeton(2, Personne, PORTEES_DE_DECISION, 300).await;
    let assemblee = &charge["organes"]["assemblee_generale"];
    let c = proposer_decision(e, assemblee, &membre(&charge, 1));
    let d = c["charge"]["decision_id"].clone();
    for (rang, (jeton, c)) in [
        (&j1, c),
        (&j1, voter(e, &d, &membre(&charge, 1), "pour")),
        (&j2, voter(e, &d, &membre(&charge, 2), "abstention")),
    ]
    .into_iter()
    .enumerate()
    {
        let a = acceptee(&b, jeton, &c).await;
        assert_eq!(a.flux_type, contrat::FluxType::Entite);
        assert_eq!(a.flux_id.as_str(), e.to_string());
        assert_eq!((a.version.get(), a.doublon), (rang as u64 + 4, false));
    }
    assert_eq!(b.ecrites(), (6, 0));
    let (s, v) = b
        .lire(&j1, &format!("/v1/audit/entite.entite/{e}/verification"))
        .await;
    assert_eq!((s, &v["resultat"]), (StatusCode::OK, &json!("intacte")));
}

// @negative @security — SEC-014, SEC-015, SEC-016, SEC-020 ; R-2, R-4, R-5, R-8, R-10, R-13, R-14, R-17 à
// R-19, R-21 par la route : 403 quand l'acte n'est pas permis à cet acteur, 422 ou 409 quand l'état ne le
// permet pas ; le seul code du contrat, sans écho, rien d'écrit.
#[actix_web::test]
async fn chaque_refus_de_decision_a_son_statut_et_son_code() {
    let b = Banc::new();
    let (e, charge) = constituee(&b).await;
    let j1 = b.jeton(1, Personne, PORTEES_DE_DECISION, 300).await;
    let proposant = b.jeton(1, Personne, &["entite:proposer"], 300).await;
    let votant = b.jeton(1, Personne, &["entite:voter"], 300).await;
    let agent = b.jeton(1, Agent, PORTEES_DE_DECISION, 300).await;
    let service = b.jeton(1, Service, PORTEES_DE_DECISION, 300).await;
    let organes = &charge["organes"];
    let (assemblee, administration) = (
        &organes["assemblee_generale"],
        &organes["organe_administration"],
    );
    let (m1, m2) = (membre(&charge, 1), membre(&charge, 2));
    let base = proposer_decision(e, assemblee, &m1);
    let d = base["charge"]["decision_id"].clone();
    acceptee(&b, &j1, &base).await;
    acceptee(&b, &j1, &voter(e, &d, &m1, "pour")).await;

    let neuf = || json!(Uuid::now_v7().to_string());
    let propose = || proposer_decision(e, assemblee, &m1);
    let avec = |champ: &str, valeur: Value| {
        let mut c = propose();
        c["charge"][champ] = valeur;
        c
    };
    let ouvrir = |organe: &Value, n: u32| {
        json!({ "type": "ouvrir_mandat", "organe_id": organe, "mandat_id": neuf(),
                "personne": commun::personne(n) })
    };
    let admettre = json!({ "type": "admettre_membre", "personne": commun::personne(2),
                           "qualite_id": neuf() });
    let vote = |titre: &Value, voix: &str| voter(e, &d, titre, voix);
    let ailleurs = voter(Uuid::now_v7(), &d, &m1, "pour");
    let blanche = vote(&m1, "blanche");
    for (cas, jeton, c, statut, code) in [
        ("R-2 proposer", &votant, propose(), 403, "hors_portee"),
        (
            "R-2 voter",
            &proposant,
            vote(&m1, "pour"),
            403,
            "hors_portee",
        ),
        ("R-4 agent", &agent, propose(), 403, "acteur_non_humain"),
        (
            "R-4 service",
            &service,
            vote(&m1, "pour"),
            403,
            "acteur_non_humain",
        ),
        ("R-5 voix hors liste", &j1, blanche, 400, "schema_invalide"),
        ("R-8", &j1, ailleurs, 422, "objet_inconnu"),
        ("R-10 autrui", &j1, vote(&m2, "pour"), 403, "sans_titre"),
        (
            "R-10 autrui propose",
            &j1,
            avec("titre", m2.clone()),
            403,
            "sans_titre",
        ),
        (
            "R-13 organe",
            &j1,
            avec("organe_id", neuf()),
            422,
            "objet_inconnu",
        ),
        (
            "R-13 décision",
            &j1,
            voter(e, &neuf(), &m1, "pour"),
            422,
            "objet_inconnu",
        ),
        (
            "R-14",
            &j1,
            avec("decision_id", d.clone()),
            409,
            "conflit_de_version",
        ),
        (
            "R-17",
            &j1,
            avec("objet", admettre),
            422,
            "titre_deja_ouvert",
        ),
        (
            "R-18",
            &j1,
            avec("objet", ouvrir(administration, 1)),
            422,
            "titre_deja_ouvert",
        ),
        (
            "R-19",
            &j1,
            avec("objet", ouvrir(assemblee, 2)),
            422,
            "organe_inadmis",
        ),
        ("R-21", &j1, vote(&m1, "contre"), 422, "voix_deja_exprimee"),
    ] {
        b.refusee(jeton, &c, statut, code, cas).await;
    }
}

const CONSTATER: &[&str] = &["entite:constater"];

// @happy — E3.2 par la route, flux 2 : 1 et 2 votent pour, 2 constate `adoptee` sous sa qualité. Quatre accusés
// du flux de l'entité, rien au journal de l'associé, la chaîne vérifiée par la route d'audit.
#[actix_web::test]
async fn flux_2_constater_par_la_route() {
    let b = Banc::new();
    let (e, charge) = constituee(&b).await;
    let j1 = b.jeton(1, Personne, PORTEES_DE_DECISION, 300).await;
    let j2 = b.jeton(2, Personne, PORTEES_DE_DECISION, 300).await;
    let (q1, q2) = (membre(&charge, 1), membre(&charge, 2));
    let c = proposer_decision(e, &charge["organes"]["assemblee_generale"], &q1);
    let d = c["charge"]["decision_id"].clone();
    acceptee(&b, &j1, &c).await;
    acceptee(&b, &j1, &voter(e, &d, &q1, "pour")).await;
    acceptee(&b, &j2, &voter(e, &d, &q2, "pour")).await;
    let constatant = b.jeton(2, Personne, CONSTATER, 300).await;
    let (s, a) = b
        .commande(&constatant, &constater(e, &d, &q2, "adoptee"))
        .await;
    let ecrites = b.ecrites();
    let (lue, v) = b
        .lire(&j1, &format!("/v1/audit/entite.entite/{e}/verification"))
        .await;
    let faux: Vec<_> = [
        (
            "accusé",
            json!([
                s.as_u16(),
                a["flux_type"],
                a["flux_id"],
                a["version"],
                a["doublon"]
            ]),
            json!([202, "entite.entite", e.to_string(), 7, false]),
        ),
        ("écritures", json!(ecrites), json!([7, 0])),
        (
            "vérification",
            json!([lue.as_u16(), v["resultat"], v["entrees"]]),
            json!([200, "intacte", 7]),
        ),
    ]
    .into_iter()
    .filter(|(_, obtenu, attendu)| obtenu != attendu)
    .map(|(cas, obtenu, attendu)| format!("- {cas} : {obtenu}, attendu {attendu}"))
    .collect();
    assert!(
        faux.is_empty(),
        "{} cas faux :\n{}",
        faux.len(),
        faux.join("\n")
    );
}

// @negative @security — SEC-014, SEC-015, SEC-016, SEC-020 ; R-2, R-4, R-5, R-8, R-10, R-13, R-20 par la route :
// 403 quand le constat n'est pas permis à cet acteur, 422 quand l'état ne le permet pas ; le seul code du contrat,
// sans écho, rien d'écrit. Chaque cas est jugé, puis tous ceux qui sont faux sont nommés.
#[actix_web::test]
async fn chaque_refus_de_constat_a_son_statut_et_son_code() {
    let b = Banc::new();
    let (e, charge) = constituee(&b).await;
    let j1 = b.jeton(1, Personne, PORTEES_DE_DECISION, 300).await;
    let votant = b.jeton(1, Personne, &["entite:voter"], 300).await;
    let constatant = b.jeton(1, Personne, CONSTATER, 300).await;
    let agent = b.jeton(1, Agent, CONSTATER, 300).await;
    let service = b.jeton(1, Service, CONSTATER, 300).await;
    let (q1, q2) = (membre(&charge, 1), membre(&charge, 2));
    let assemblee = &charge["organes"]["assemblee_generale"];
    let mut decisions = Vec::new();
    for _ in 0..2 {
        let c = proposer_decision(e, assemblee, &q1);
        acceptee(&b, &j1, &c).await;
        decisions.push(c["charge"]["decision_id"].clone());
    }
    let (d, close) = (&decisions[0], &decisions[1]);
    let neuf = json!(Uuid::now_v7().to_string());
    let mut faux = Vec::new();
    let (statut, rendu) = b
        .commande(&constatant, &constater(e, close, &q1, "adoptee"))
        .await;
    if statut != StatusCode::ACCEPTED {
        faux.push(format!("- clore : {statut} {rendu}"));
    }
    for (cas, jeton, c, statut, code) in [
        (
            "R-2",
            &votant,
            constater(e, d, &q1, "adoptee"),
            403,
            "hors_portee",
        ),
        (
            "R-4 agent",
            &agent,
            constater(e, d, &q1, "adoptee"),
            403,
            "acteur_non_humain",
        ),
        (
            "R-4 service",
            &service,
            constater(e, d, &q1, "adoptee"),
            403,
            "acteur_non_humain",
        ),
        (
            "R-5 hors liste",
            &constatant,
            constater(e, d, &q1, "adoptée"),
            400,
            "schema_invalide",
        ),
        (
            "R-8",
            &constatant,
            constater(Uuid::now_v7(), d, &q1, "adoptee"),
            422,
            "objet_inconnu",
        ),
        (
            "R-10",
            &constatant,
            constater(e, d, &q2, "adoptee"),
            403,
            "sans_titre",
        ),
        (
            "R-10 close",
            &constatant,
            constater(e, close, &q2, "adoptee"),
            403,
            "sans_titre",
        ),
        (
            "R-13",
            &constatant,
            constater(e, &neuf, &q1, "adoptee"),
            422,
            "objet_inconnu",
        ),
        (
            "R-20 constat",
            &constatant,
            constater(e, close, &q1, "adoptee"),
            422,
            "objet_clos",
        ),
        (
            "R-20 voix",
            &votant,
            voter(e, close, &q1, "pour"),
            422,
            "objet_clos",
        ),
    ] {
        let avant = b.ecrites();
        let (s, corps) = b.commande(jeton, &c).await;
        let ecrit = b.ecrites() != avant;
        if (s.as_u16(), &corps, ecrit) != (statut, &json!({ "code": code }), false) {
            faux.push(format!(
                "- {cas} : {s} {corps}, écrit : {ecrit} ; attendu {statut} {code}"
            ));
        }
    }
    assert!(
        faux.is_empty(),
        "{} cas faux :\n{}",
        faux.len(),
        faux.join("\n")
    );
}

// @security — SEC-010 étendu, I-12, par la route : tous les titulaires votent pour, sous des jetons porteurs
// aussi de `entite:constater`. Chaque commande laisse une seule entrée : rien, derrière la route, ne constate à
// leur place. Le constat de 2 passe ensuite, et lui seul clôt.
#[actix_web::test]
async fn sec_010_rien_derriere_la_route_ne_constate_d_office() {
    let b = Banc::new();
    let (e, charge) = constituee(&b).await;
    let toutes: &[&str] = &["entite:proposer", "entite:voter", "entite:constater"];
    let j1 = b.jeton(1, Personne, toutes, 300).await;
    let j2 = b.jeton(2, Personne, toutes, 300).await;
    let (q1, q2) = (membre(&charge, 1), membre(&charge, 2));
    let c = proposer_decision(e, &charge["organes"]["assemblee_generale"], &q1);
    let d = c["charge"]["decision_id"].clone();
    let mut faux = Vec::new();
    for (entrees, nom, jeton, c) in [
        (4, "proposer", &j1, c),
        (5, "1 vote pour", &j1, voter(e, &d, &q1, "pour")),
        (6, "2 vote pour", &j2, voter(e, &d, &q2, "pour")),
        (7, "2 constate", &j2, constater(e, &d, &q2, "adoptee")),
    ] {
        let (s, corps) = b.commande(jeton, &c).await;
        let ecrites = b.ecrites();
        if s != StatusCode::ACCEPTED || ecrites != (entrees, 0) {
            faux.push(format!(
                "- {nom} : {s} {corps}, écrites {ecrites:?}, attendu ({entrees}, 0)"
            ));
        }
    }
    assert!(
        faux.is_empty(),
        "{} cas faux :\n{}",
        faux.len(),
        faux.join("\n")
    );
}
