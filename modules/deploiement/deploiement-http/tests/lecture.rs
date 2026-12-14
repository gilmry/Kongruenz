//! La vue des demandes de déploiement par la route (contrat v0.4.0, story L.3b ; ADR-019 § 3) :
//! `GET /v1/deploiements/{demande_id}` sert l'état d'une demande, sa cible demandée et, dès
//! l'autorisation, la cible lue dans le fait `Autorisee` lui-même, avec sa version et son hachage
//! d'entrée, que l'exécutant confronte à la vérification de la chaîne avant d'agir. La vue de
//! l'associé n'est plus affectée par les faits du déploiement (attente-l3 L3-8 ; attente-l3b
//! L3b-2). Adaptateurs en mémoire du noyau ; les mêmes, réels, sont joués par le gate `services`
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
    Banc, DEMANDER, PRODUCTION, PROPOSER, RENDRE_COMPTE, REVISION, autoriser, commande,
    constater_application, demander, proposer,
};
use kongruenz_contrat as contrat;
use kongruenz_kernel::enveloppe::NatureActeur::{Agent, Personne, Service};
use serde_json::{Value, json};
use uuid::Uuid;

/// La cible fictive de `demander` (Taginy, production, poste-k3d).
fn cible() -> Value {
    json!({ "application": "taginy", "revision": REVISION, "environnement": "production",
            "substrat": "poste-k3d" })
}

/// Les trois jetons du circuit : agent demandeur, personne qui consent, exécutant.
async fn acteurs(b: &Banc) -> (String, String, String) {
    (
        b.jeton("agent", Agent, "agent", &[DEMANDER]).await,
        b.jeton("1", Personne, "associe", &[PRODUCTION]).await,
        b.jeton("executant", Service, "executant", &[RENDRE_COMPTE])
            .await,
    )
}

/// Une demande d'agent autorisée par une personne ; rend l'accusé de l'autorisation.
async fn demande_autorisee(b: &Banc, d: Uuid, agent: &str, personne: &str) -> Value {
    assert_eq!(
        b.commande(agent, &demander(d)).await.0,
        StatusCode::ACCEPTED
    );
    let (s, a2) = b.commande(personne, &autoriser(d)).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{a2}");
    a2
}

// @happy @security — ADR-019 § 3 : l'exécutant lit par la route la demande autorisée, avec la
// cible exacte du fait `Autorisee`, sa version (2) et son hachage d'entrée, celui de l'accusé de
// l'autorisation et le dernier de la chaîne vérifiée ; ni acteur ni `jti` dans la réponse.
#[actix_web::test]
async fn demande_autorisee_lue_par_la_route_avec_sa_cible_exacte() {
    let b = Banc::new();
    let d = Uuid::now_v7();
    let (agent, personne, executant) = acteurs(&b).await;
    let a2 = demande_autorisee(&b, d, &agent, &personne).await;

    let (s, v) = b.lire(&executant, &d.to_string()).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let texte = v.to_string();
    for seme in ["sujet-fictif", "jti-fictif", "fictif."] {
        assert!(!texte.contains(seme), "la vue laisse voir {seme}");
    }
    let vue: contrat::Deploiement = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(vue.demande_id.as_str(), d.to_string());
    assert_eq!(vue.etat, contrat::EtatDeploiement::Autorisee);
    assert_eq!(vue.version.get(), 2);
    assert_eq!(v["cible"], cible());
    assert_eq!(v["autorisation"]["cible"], cible());
    assert_eq!(v["autorisation"]["version"], json!(2));
    assert_eq!(v["autorisation"]["hash_entree"], a2["hash_entree"]);
    assert_eq!(vue.chaine.resultat, contrat::ResultatChaine::Intacte);

    let (_, verification) = b.verification(&executant, d).await;
    assert_eq!(verification["dernier_hash"], a2["hash_entree"]);
}

// @happy — une demande d'agent seule est une proposition : état `demandee`, sans autorisation.
// Après le constat de l'exécutant, l'état suit (`appliquee`, version 3) et l'autorisation reste
// celle du fait `Autorisee` (version 2, son hachage), jamais celle du dernier fait.
#[actix_web::test]
async fn etat_de_la_demande_avant_et_apres_le_constat() {
    let b = Banc::new();
    let d = Uuid::now_v7();
    let (agent, personne, executant) = acteurs(&b).await;
    assert_eq!(
        b.commande(&agent, &demander(d)).await.0,
        StatusCode::ACCEPTED
    );
    let (s, v) = b.lire(&personne, &d.to_string()).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["etat"], json!("demandee"));
    assert_eq!(v["version"], json!(1));
    assert!(v.get("autorisation").is_none(), "{v}");

    let (s, a2) = b.commande(&personne, &autoriser(d)).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{a2}");
    let (s, a3) = b.commande(&executant, &constater_application(d)).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{a3}");
    let (s, v) = b.lire(&executant, &d.to_string()).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["etat"], json!("appliquee"));
    assert_eq!(v["version"], json!(3));
    assert_eq!(v["autorisation"]["version"], json!(2));
    assert_eq!(v["autorisation"]["hash_entree"], a2["hash_entree"]);
    assert_ne!(v["autorisation"]["hash_entree"], a3["hash_entree"]);

    // Échec constaté sur une autre demande : `echouee`.
    let e = Uuid::now_v7();
    demande_autorisee(&b, e, &agent, &personne).await;
    let echec = commande(
        "deploiement.demande.ConstaterEchec",
        json!({ "demande_id": e.to_string(), "substrat": "poste-k3d",
                "motif": "reconciliation_echouee" }),
    );
    assert_eq!(b.commande(&executant, &echec).await.0, StatusCode::ACCEPTED);
    let (_, v) = b.lire(&executant, &e.to_string()).await;
    assert_eq!(v["etat"], json!("echouee"));
}

// @negative @security — une demande inconnue ou un identifiant hors forme : 404 `objet_inconnu`,
// sans écho ; sans jeton ou au jeton inconnu : 401, la vue n'est pas lue.
#[actix_web::test]
async fn demande_inconnue_et_lecture_sans_jeton_refusees() {
    let b = Banc::new();
    let d = Uuid::now_v7();
    let (agent, personne, _) = acteurs(&b).await;
    demande_autorisee(&b, d, &agent, &personne).await;
    for id in [Uuid::now_v7().to_string(), "pas-un-uuid".to_owned()] {
        assert_eq!(
            b.lire(&personne, &id).await,
            (StatusCode::NOT_FOUND, json!({ "code": "objet_inconnu" })),
            "{id}"
        );
    }
    assert_eq!(
        b.lire("fictif.inconnu", &d.to_string()).await,
        (
            StatusCode::UNAUTHORIZED,
            json!({ "code": "jeton_invalide" })
        )
    );
    let (s, r) = b
        .envoyer(actix_web::test::TestRequest::get().uri(&format!("/v1/deploiements/{d}")))
        .await;
    assert_eq!(
        (s, r),
        (StatusCode::UNAUTHORIZED, json!({ "code": "jeton_absent" }))
    );
    // Sans le module du déploiement, toute demande est inconnue.
    let seul = Banc::sans_deploiement();
    let j = seul.jeton("1", Personne, "associe", &[PRODUCTION]).await;
    assert_eq!(
        seul.lire(&j, &d.to_string()).await,
        (StatusCode::NOT_FOUND, json!({ "code": "objet_inconnu" }))
    );
}

// @edge — le redémarrage du binaire : une vue neuve, reconstruite depuis le magasin d'audit, sert
// exactement ce que servait la vue nourrie au fil des commandes.
#[actix_web::test]
async fn rejeu_du_demarrage_reconstruit_la_vue() {
    let mut b = Banc::new();
    let (agent, personne, executant) = acteurs(&b).await;
    let demandes = [Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7()];
    let [d1, d2, d3] = demandes;
    demande_autorisee(&b, d1, &agent, &personne).await;
    assert_eq!(
        b.commande(&executant, &constater_application(d1)).await.0,
        StatusCode::ACCEPTED
    );
    demande_autorisee(&b, d2, &agent, &personne).await;
    assert_eq!(
        b.commande(&agent, &demander(d3)).await.0,
        StatusCode::ACCEPTED
    );
    let mut avant = Vec::new();
    for (d, etat) in demandes
        .into_iter()
        .zip(["appliquee", "autorisee", "demandee"])
    {
        let lue = b.lire(&executant, &d.to_string()).await;
        assert_eq!(lue.0, StatusCode::OK, "{d}");
        assert_eq!(lue.1["etat"], json!(etat), "{d}");
        avant.push(lue);
    }
    assert_eq!(b.redemarrer(), 0, "aucun fait refusé au rejeu");
    for (d, attendu) in demandes.into_iter().zip(avant) {
        assert_eq!(b.lire(&executant, &d.to_string()).await, attendu, "{d}");
    }
    assert_eq!(b.vue.refus(), 0);
}

// @security — ADR-019 § 3 : la cible autorisée se lit dans le fait `Autorisee` signé, jamais
// dans la demande. Une autorisation signée et chaînée d'une autre cible (que le cas d'usage
// n'écrit jamais : elle arrive au magasin par un autre chemin) apparaît telle qu'elle est signée,
// à côté de la cible demandée : l'exécutant voit l'écart, il ne reçoit pas la cible demandée.
#[actix_web::test]
async fn la_vue_sert_la_cible_signee_de_l_autorisation() {
    let mut b = Banc::new();
    let d = Uuid::now_v7();
    let (agent, _, executant) = acteurs(&b).await;
    assert_eq!(
        b.commande(&agent, &demander(d)).await.0,
        StatusCode::ACCEPTED
    );
    let autre = json!({ "application": "carnet", "revision": REVISION,
                        "environnement": "production", "substrat": "poste-k3d" });
    b.pousser_autorisation(d, &autre).await;
    assert_eq!(b.redemarrer(), 0);
    let (s, v) = b.lire(&executant, &d.to_string()).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["etat"], json!("autorisee"));
    assert_eq!(v["cible"], cible());
    assert_eq!(v["autorisation"]["cible"], autre);
    assert_eq!(
        v["autorisation"]["hash_entree"].as_str(),
        Some(b.flux_de(d).await[1].hash_entree.to_string().as_str())
    );
    assert_eq!(v["chaine"]["resultat"], json!("intacte"));
}

// @security — attente-l3 L3-8 (attente-l3b L3b-2) : la vue de l'associé, reconstruite depuis le
// magasin commun, ne compte pas les faits du déploiement comme refusés et n'en sert aucun ; une
// chaîne de déploiement rompue ne rend pas `rompue` l'état des chaînes de `GET /v1/faits`, mais se
// lit sur la vue de sa demande (200, `rompue`), jamais en 404 ni en 500.
#[actix_web::test]
async fn vue_de_l_associe_non_affectee_par_le_deploiement() {
    let b = Banc::new();
    let d = Uuid::now_v7();
    let (agent, personne, executant) = acteurs(&b).await;
    demande_autorisee(&b, d, &agent, &personne).await;
    assert_eq!(
        b.commande(&executant, &constater_application(d)).await.0,
        StatusCode::ACCEPTED
    );
    let associe = b.jeton("2", Personne, "associe", &[PROPOSER]).await;
    assert_eq!(
        b.commande(&associe, &proposer(Uuid::now_v7())).await.0,
        StatusCode::ACCEPTED
    );

    b.projection
        .reconstruire(&commun::JournalSurMagasin(b.magasin.clone()))
        .await
        .unwrap();
    assert_eq!(
        b.projection.refus(),
        0,
        "faits du déploiement comptés refusés"
    );

    // Une quatrième entrée au flux de la demande, scellée puis altérée : sa charge ne redonne
    // plus son hachage (la chaîne de la demande est rompue).
    let derniere = b.flux_de(d).await[2].clone();
    let env = deploiement_application::service::enveloppe_du_fait(
        &derniere.enveloppe,
        contrat::TypeMessage::DeploiementEchouee,
        derniere.version().next(),
        commun::maintenant(),
    )
    .unwrap();
    let charge: contrat::Charge = serde_json::from_value(json!({ "demande_id": d.to_string(),
        "substrat": "poste-k3d", "motif": "chaine_rompue" }))
    .unwrap();
    let mut fautive =
        kongruenz_kernel::audit::sceller(Some(&derniere), env, &charge, b.signataire.as_ref())
            .await
            .unwrap();
    fautive.charge.push(b' ');
    b.magasin.pousser(fautive).await;

    let (s, page) = b.faits(&associe).await;
    assert_eq!(s, StatusCode::OK, "{page}");
    assert_eq!(page["chaine"]["resultat"], json!("intacte"), "{page}");
    // Le journal relu ne porte que des faits du déploiement : la vue de l'associé n'en sert aucun.
    assert_eq!(page["faits"], json!([]), "{page}");

    let (s, v) = b.lire(&executant, &d.to_string()).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["chaine"]["resultat"], json!("rompue"), "{v}");
    assert_eq!(v["etat"], json!("appliquee"));
    let (_, verification) = b.verification(&executant, d).await;
    assert_eq!(verification["resultat"], json!("rompue"));
}

/// Un fait `Autorisee` de la demande `d` pour sa cible exacte, scellé par `signataire` sur
/// `precedent` (le fait `Demandee`, ou une copie altérée), puis poussé au magasin hors de tout cas
/// d'usage.
async fn pousser_autorisee(
    b: &Banc,
    d: Uuid,
    precedent: &kongruenz_kernel::audit::EntreeAudit,
    signataire: &dyn kongruenz_kernel::audit::Signataire,
) {
    let env = deploiement_application::service::enveloppe_du_fait(
        &precedent.enveloppe,
        contrat::TypeMessage::DeploiementAutorisee,
        precedent.version().next(),
        commun::maintenant(),
    )
    .unwrap();
    let mut charge = cible();
    charge["demande_id"] = json!(d.to_string());
    charge["autorisation"] = json!("autoriser");
    let charge: contrat::Charge = serde_json::from_value(charge).unwrap();
    let entree = kongruenz_kernel::audit::sceller(Some(precedent), env, &charge, signataire)
        .await
        .unwrap();
    b.magasin.pousser(entree).await;
}

// @security — ADR-019 § 3 : la vue ne sert une autorisation qu'après en avoir vérifié la signature
// et le chaînage. Une autorisation signée d'une clé hors du trousseau, ou validement signée mais
// chaînée sur un autre précédent que le fait `Demandee`, est refusée et comptée au rejeu : la
// demande reste `demandee`, sans autorisation, et sa chaîne se lit `rompue`.
#[actix_web::test]
async fn la_vue_refuse_une_autorisation_non_verifiee_ou_mal_chainee() {
    let mut b = Banc::new();
    let (agent, _, executant) = acteurs(&b).await;
    let demandes = [Uuid::now_v7(), Uuid::now_v7()];
    let [cle_inconnue, mal_chainee] = demandes;
    for d in demandes {
        assert_eq!(
            b.commande(&agent, &demander(d)).await.0,
            StatusCode::ACCEPTED
        );
    }

    let etranger = kongruenz_memoire::SignataireLocal::new("etranger-essai").unwrap();
    let v1 = b.flux_de(cle_inconnue).await[0].clone();
    pousser_autorisee(&b, cle_inconnue, &v1, &etranger).await;

    let mut autre_precedent = b.flux_de(mal_chainee).await[0].clone();
    autre_precedent.hash_entree = b.flux_de(cle_inconnue).await[0].hash_entree;
    pousser_autorisee(&b, mal_chainee, &autre_precedent, b.signataire.as_ref()).await;

    assert_eq!(b.redemarrer(), 2, "deux autorisations refusées au rejeu");
    assert_eq!(b.vue.refus(), 2);
    for d in demandes {
        let (s, v) = b.lire(&executant, &d.to_string()).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        assert_eq!(v["etat"], json!("demandee"), "{v}");
        assert!(v.get("autorisation").is_none(), "{v}");
        assert_eq!(v["chaine"]["resultat"], json!("rompue"), "{v}");
    }
}
