//! Story 2.3 : adaptateur HTTP actix-web, selon le contrat (ADR-013, ADR-016). Story 3.1 :
//! `POST /v1/faits` refusé, lecture servie.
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
use associe_application::{Emetteur, Politique, ServiceAssocie};
use associe_http::BORNE_CORPS;
use associe_http::absents::{NonPret, SignataireAbsent};
use commun::*;
use commun_http::*;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::audit::CleId;
use kongruenz_kernel::enveloppe::{ActeurId, JetonId, NatureActeur, Role};
use kongruenz_kernel::habilitation::{Habilitation, Habilitations, Niveau, Portee};
use kongruenz_kernel::time::{FixedClock, OccurredAt};
use serde_json::{Value, json};

/// Le statut attendu de chaque code, écrit ici sans passer par l'adaptateur (attente-associe
/// B-6, `[à confirmer]`).
const fn statut_attendu(code: CodeRefus) -> u16 {
    use CodeRefus as C;
    match code {
        C::SchemaInvalide | C::TypeInconnu | C::VocabulaireIncompatible => 400,
        C::JetonAbsent | C::JetonInvalide | C::JetonExpire | C::JetonRevoque => 401,
        C::HorsPortee
        | C::NiveauInsuffisant
        | C::ActeurNonHumain
        | C::NatureNonAdmise
        | C::MemeDemandeur
        | C::SansTitre => 403,
        C::FluxInconnu => 404,
        C::ConflitDeVersion => 409,
        C::ObjetInconnu
        | C::ObjetClos
        | C::ConflitNonEscalade
        | C::NonAutorisee
        | C::CibleDifferente
        | C::VoixDejaExprimee
        | C::DecisionNonAdoptee
        | C::PlafondAffaibli
        | C::TitreDejaOuvert
        | C::OrganeInadmis => 422,
        C::SignataireIndisponible => 503,
    }
}

/// Le corps d'un refus : exactement `{"code": <code>}`.
fn corps_refus(code: CodeRefus) -> Value {
    json!({ "code": code })
}

/// Une réponse servie ne contient ni sujet, ni `jti`, ni jeton, ni charge (FR-020, SEC-009).
fn sans_valeur_semee(corps: &[u8], e: &Emetteur, jeton: &str) {
    let texte = String::from_utf8_lossy(corps);
    for seme in [
        e.acteur.to_string(),
        e.jeton_id.to_string(),
        jeton.to_owned(),
        "doctrine-fictive-1".to_owned(),
    ] {
        assert!(!texte.contains(&seme), "la réponse laisse voir {seme}");
    }
}

/// Un émetteur dont l'habilitation (toutes portées) a le niveau et l'échéance donnés.
async fn emetteur_sur_mesure(b: &Banc, n: u8, niveau: u8, expire_le: OccurredAt) -> Emetteur {
    let e = Emetteur {
        acteur: ActeurId::try_from(format!("sujet-fictif-{n}")).unwrap(),
        nature: NatureActeur::Personne,
        role: Role::try_from("associe").unwrap(),
        jeton_id: JetonId::try_from(format!("jti-fictif-sur-mesure-{n}")).unwrap(),
    };
    b.habilitations
        .deposer(
            e.jeton_id.clone(),
            Habilitation {
                sujet: e.acteur.clone(),
                nature_acteur: NatureActeur::Personne,
                role: e.role.clone(),
                portees: PORTEES
                    .iter()
                    .map(|p| Portee::try_from(*p).unwrap())
                    .collect(),
                niveau: Niveau(niveau),
                expire_le,
                emis_le: OccurredAt(expire_le.0 - chrono::Duration::seconds(300)),
                session: None,
            },
        )
        .await
        .unwrap();
    e
}

// @happy — commande acceptée : 202 et un `Accuse` du contrat ; le même message_id rejoué renvoie
// le même accusé, `doublon: true`.
#[actix_web::test]
async fn commande_acceptee_puis_rejouee_meme_accuse() {
    let b = Banc::avec_vue();
    let jetons = Arc::new(Jetons::default());
    let a = assemblage(&b, jetons.clone());
    let emetteur = b.emetteur(1, NatureActeur::Personne).await;
    let j = jetons.emettre(&emetteur);
    let corps = proposer(id(), id());
    let (s1, r1) = envoyer(&a, commande(&j, &corps)).await;
    assert_eq!(s1, StatusCode::ACCEPTED);
    sans_valeur_semee(&r1, &emetteur, &j);
    let premier: Value = serde_json::from_slice(&r1).unwrap();
    valider("Accuse", &premier);
    assert_eq!(premier["doublon"], json!(false));
    assert_eq!(premier["message_id"], corps["message_id"]);
    let (s2, r2) = envoyer(&a, commande(&j, &corps)).await;
    assert_eq!(s2, StatusCode::ACCEPTED);
    let rejoue: Value = serde_json::from_slice(&r2).unwrap();
    assert_eq!(rejoue["doublon"], json!(true));
    for champ in [
        "message_id",
        "fait_id",
        "flux_type",
        "flux_id",
        "version",
        "hash_entree",
    ] {
        assert_eq!(rejoue[champ], premier[champ], "{champ}");
    }
    assert_eq!(b.journal.len(), 1);
}

// @negative — chaque code de refus du contrat est atteint au moins une fois, avec son statut et
// un corps réduit au code : ni charge, ni jeton, ni sujet en écho.
#[actix_web::test]
#[allow(
    clippy::too_many_lines,
    reason = "un cas par code du contrat, lus d'un trait"
)]
async fn chaque_code_de_refus_atteint_sans_echo() {
    let b = Banc::avec_vue();
    let jetons = Arc::new(Jetons::default());
    let a = assemblage(&b, jetons.clone());
    let personne = b.emetteur(1, NatureActeur::Personne).await;
    let j = jetons.emettre(&personne);
    let agent = jetons.emettre(&b.emetteur(9, NatureActeur::Agent).await);
    let hors_portee = jetons.emettre(
        &b.emetteur_avec(4, NatureActeur::Personne, &["associe.rfc.consentir"])
            .await,
    );
    let expire = jetons.emettre(&emetteur_sur_mesure(&b, 5, 2, b.maintenant).await);
    let niveau_bas = jetons.emettre(
        &emetteur_sur_mesure(
            &b,
            6,
            0,
            OccurredAt(b.maintenant.0 + chrono::Duration::seconds(300)),
        )
        .await,
    );
    let revoque = jetons.emettre(&b.emetteur(7, NatureActeur::Personne).await);
    jetons.revoquer(&revoque);

    // Objets préparés : une proposition ouverte, un conflit escaladé, un conflit en attente.
    let (p, escalade, en_attente) = (id(), id(), id());
    for corps in [
        proposer(id(), p),
        signaler(id(), escalade),
        decider(id(), escalade),
    ] {
        assert_eq!(
            envoyer(&a, commande(&j, &corps)).await.0,
            StatusCode::ACCEPTED
        );
    }
    assert_eq!(
        envoyer(&a, commande(&j, &signaler(id(), en_attente)))
            .await
            .0,
        StatusCode::ACCEPTED
    );

    let mut champ_inconnu = proposer(id(), id());
    champ_inconnu["commentaire"] = json!("texte-seme-libre");
    let mut version_2 = proposer(id(), id());
    version_2["version"] = json!(2);
    let mut type_hors_liste = proposer(id(), id());
    type_hors_liste["type"] = json!("associe.rfc.Supprimer");
    let mut evenement = proposer(id(), id());
    evenement["type"] = json!("associe.rfc.Proposee");

    let cas: Vec<(CodeRefus, TestRequest)> = vec![
        (
            CodeRefus::JetonAbsent,
            TestRequest::post()
                .uri("/v1/commandes")
                .set_json(proposer(id(), id())),
        ),
        (
            CodeRefus::JetonInvalide,
            commande("fictif.inconnu", &proposer(id(), id())),
        ),
        (
            CodeRefus::JetonExpire,
            commande(&expire, &proposer(id(), id())),
        ),
        (
            CodeRefus::JetonRevoque,
            commande(&revoque, &proposer(id(), id())),
        ),
        (
            CodeRefus::HorsPortee,
            commande(&hors_portee, &proposer(id(), id())),
        ),
        (
            CodeRefus::NiveauInsuffisant,
            commande(&niveau_bas, &proposer(id(), id())),
        ),
        (
            CodeRefus::ActeurNonHumain,
            commande(&agent, &proposer(id(), id())),
        ),
        (CodeRefus::SchemaInvalide, commande(&j, &champ_inconnu)),
        (CodeRefus::TypeInconnu, commande(&j, &version_2)),
        (CodeRefus::TypeInconnu, commande(&j, &type_hors_liste)),
        (CodeRefus::VocabulaireIncompatible, commande(&j, &evenement)),
        (
            CodeRefus::ObjetInconnu,
            commande(&j, &consentir(id(), id())),
        ),
        (CodeRefus::ObjetClos, commande(&j, &decider(id(), escalade))),
        (
            CodeRefus::ConflitNonEscalade,
            commande(&j, &proposer_citant(id(), id(), en_attente)),
        ),
        (
            CodeRefus::ConflitDeVersion,
            commande(&j, &proposer(id(), p)),
        ),
        (
            CodeRefus::FluxInconnu,
            TestRequest::get()
                .uri(&format!("/v1/audit/associe.inconnu/{p}/verification"))
                .insert_header(("Authorization", format!("Bearer {j}"))),
        ),
    ];
    // Signataire indisponible : même journal et mêmes habilitations, sans signataire.
    let mut sans_signataire = a.clone();
    sans_signataire.service = Arc::new(
        ServiceAssocie::new(
            b.journal.clone(),
            b.habilitations.clone(),
            b.revocations.clone(),
            Arc::new(SignataireAbsent::new(
                CleId::try_from("absente".to_owned()).unwrap(),
            )),
            Arc::new(FixedClock::new(b.maintenant)),
            Politique::default(),
        )
        .unwrap(),
    );
    let (s, r) = envoyer(&sans_signataire, commande(&j, &proposer(id(), id()))).await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        serde_json::from_slice::<Value>(&r).unwrap(),
        corps_refus(CodeRefus::SignataireIndisponible)
    );

    let avant = b.journal.len();
    let mut atteints = vec![CodeRefus::SignataireIndisponible];
    let semes = [
        j.clone(),
        expire.clone(),
        revoque.clone(),
        personne.acteur.to_string(),
        personne.jeton_id.to_string(),
        "doctrine-fictive-1".to_owned(),
        "texte-seme-libre".to_owned(),
    ];
    for (code, req) in cas {
        let (s, r) = envoyer(&a, req).await;
        assert_eq!(s.as_u16(), statut_attendu(code), "{code:?}");
        let corps: Value = serde_json::from_slice(&r).unwrap();
        assert_eq!(corps, corps_refus(code), "{code:?}");
        valider("Refus", &corps);
        let texte = String::from_utf8(r).unwrap();
        for seme in &semes {
            assert!(
                !texte.contains(seme.as_str()),
                "{code:?} fait écho de {seme}"
            );
        }
        atteints.push(code);
    }
    assert_eq!(b.journal.len(), avant, "aucun refus n'écrit au journal");
    atteints.sort_by_key(|c| format!("{c:?}"));
    atteints.dedup();
    // Les seize codes que l'associé peut rendre ; les quatre du déploiement (contrat v0.4.0) sont
    // atteints par la route dans `deploiement-http` (tests `route.rs`).
    assert_eq!(
        atteints.len(),
        16,
        "les seize codes de l'associé : {atteints:?}"
    );
}

// @edge — corps vide, corps à la borne et au-delà, en-tête `Authorization` mal formé.
#[actix_web::test]
async fn corps_vide_borne_et_autorisation_mal_formee() {
    let b = Banc::avec_vue();
    let jetons = Arc::new(Jetons::default());
    let a = assemblage(&b, jetons.clone());
    let j = jetons.emettre(&b.emetteur(1, NatureActeur::Personne).await);
    let auth = ("Authorization", format!("Bearer {j}"));
    let json = ("Content-Type", "application/json");

    let vide = TestRequest::post()
        .uri("/v1/commandes")
        .insert_header(auth.clone())
        .insert_header(json);
    assert_eq!(envoyer(&a, vide).await.0, StatusCode::BAD_REQUEST);

    // Une commande valide complétée d'espaces jusqu'à la borne exacte : acceptée.
    let mut texte = serde_json::to_string(&proposer(id(), id())).unwrap();
    texte.push_str(&" ".repeat(BORNE_CORPS - texte.len()));
    assert_eq!(texte.len(), BORNE_CORPS);
    let a_la_borne = TestRequest::post()
        .uri("/v1/commandes")
        .insert_header(auth.clone())
        .insert_header(json)
        .set_payload(texte.clone());
    assert_eq!(envoyer(&a, a_la_borne).await.0, StatusCode::ACCEPTED);
    // Un octet de plus : refusé, sans effet.
    let mut au_dela = serde_json::to_string(&proposer(id(), id())).unwrap();
    au_dela.push_str(&" ".repeat(BORNE_CORPS + 1 - au_dela.len()));
    let (s, r) = envoyer(
        &a,
        TestRequest::post()
            .uri("/v1/commandes")
            .insert_header(auth.clone())
            .insert_header(json)
            .set_payload(au_dela),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(
        serde_json::from_slice::<Value>(&r).unwrap(),
        corps_refus(CodeRefus::SchemaInvalide)
    );
    // Sans type JSON déclaré : refusé.
    let sans_type = TestRequest::post()
        .uri("/v1/commandes")
        .insert_header(auth)
        .set_payload(serde_json::to_string(&proposer(id(), id())).unwrap());
    assert_eq!(envoyer(&a, sans_type).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(b.journal.len(), 1);

    for mal_forme in [
        format!("Basic {j}"),
        "Bearer ".to_owned(),
        format!("Bearer {j} {j}"),
        format!("bearer {j}"),
        format!("Bearer {}", "a".repeat(8193)),
    ] {
        let req = TestRequest::post()
            .uri("/v1/commandes")
            .insert_header(("Authorization", mal_forme))
            .set_json(proposer(id(), id()));
        let (s, r) = envoyer(&a, req).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED);
        assert_eq!(
            serde_json::from_slice::<Value>(&r).unwrap(),
            corps_refus(CodeRefus::JetonInvalide)
        );
    }
    assert_eq!(b.journal.len(), 1);
}

// @security — `/sante` et `/pret` répondent sans corps : aucune configuration exposée ; `/pret`
// rend 503 quand une dépendance manque.
#[actix_web::test]
async fn sante_et_pret_sans_configuration() {
    let b = Banc::avec_vue();
    let mut a = assemblage(&b, Arc::new(Jetons::default()));
    for chemin in ["/sante", "/pret"] {
        let (s, r) = envoyer(&a, TestRequest::get().uri(chemin)).await;
        assert_eq!(s, StatusCode::OK, "{chemin}");
        assert!(r.is_empty(), "{chemin} expose un corps");
    }
    a.sonde = Arc::new(NonPret);
    let (s, r) = envoyer(&a, TestRequest::get().uri("/pret")).await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
    assert!(r.is_empty());
}

// @negative (story 3.1) — `POST`, `PUT`, `DELETE` sur `/v1/faits` : refusés (405), sans effet ni
// écho ; la vue reste en lecture seule.
#[actix_web::test]
async fn ecrire_sur_faits_refuse_sans_effet() {
    let b = Banc::avec_vue();
    let jetons = Arc::new(Jetons::default());
    let a = assemblage(&b, jetons.clone());
    let j = jetons.emettre(&b.emetteur(1, NatureActeur::Personne).await);
    assert_eq!(
        envoyer(&a, commande(&j, &proposer(id(), id()))).await.0,
        StatusCode::ACCEPTED
    );
    let avant = b.projection.faits(0, 200);
    for req in [
        TestRequest::post(),
        TestRequest::put(),
        TestRequest::delete(),
    ] {
        let req = req
            .uri("/v1/faits")
            .insert_header(("Authorization", format!("Bearer {j}")))
            .set_json(json!({ "faits": [], "seme": "texte-seme-libre" }));
        let (s, r) = envoyer(&a, req).await;
        assert_eq!(s, StatusCode::METHOD_NOT_ALLOWED);
        assert!(!String::from_utf8_lossy(&r).contains("texte-seme-libre"));
    }
    assert_eq!(b.journal.len(), 1);
    assert_eq!(b.projection.faits(0, 200), avant);
}

// @happy et @security (story 3.1) — lecture servie : une page de faits du contrat et la
// vérification d'un flux, sans valeur semée ; sans jeton, 401 ; paramètre hors contrat, 400.
#[actix_web::test]
async fn lecture_servie_selon_le_contrat() {
    let b = Banc::avec_vue();
    let jetons = Arc::new(Jetons::default());
    let a = assemblage(&b, jetons.clone());
    let emetteur = b.emetteur(1, NatureActeur::Personne).await;
    let j = jetons.emettre(&emetteur);
    let p = id();
    envoyer(&a, commande(&j, &proposer(id(), p))).await;
    envoyer(&a, commande(&j, &consentir(id(), p))).await;
    let auth = ("Authorization", format!("Bearer {j}"));

    let (s, r) = envoyer(
        &a,
        TestRequest::get()
            .uri("/v1/faits?limite=1")
            .insert_header(auth.clone()),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    sans_valeur_semee(&r, &emetteur, &j);
    let page: Value = serde_json::from_slice(&r).unwrap();
    valider("PageFaits", &page);
    assert_eq!(page["faits"].as_array().unwrap().len(), 1);
    assert_eq!(page["suivant"], json!(1));
    let (_, r) = envoyer(
        &a,
        TestRequest::get()
            .uri("/v1/faits?apres=1")
            .insert_header(auth.clone()),
    )
    .await;
    let suite: Value = serde_json::from_slice(&r).unwrap();
    assert_eq!(suite["faits"][0]["etat"], json!("consentie"));

    let (s, r) = envoyer(
        &a,
        TestRequest::get()
            .uri(&format!("/v1/audit/associe.rfc/{p}/verification"))
            .insert_header(auth.clone()),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    sans_valeur_semee(&r, &emetteur, &j);
    let v: Value = serde_json::from_slice(&r).unwrap();
    valider("Verification", &v);
    assert_eq!(v["resultat"], json!("intacte"));
    assert_eq!(v["entrees"], json!(2));

    for (uri, attendu) in [
        ("/v1/faits?limite=0", CodeRefus::SchemaInvalide),
        ("/v1/faits?limite=201", CodeRefus::SchemaInvalide),
        ("/v1/faits?apres=-1", CodeRefus::SchemaInvalide),
        ("/v1/faits?inconnu=1", CodeRefus::SchemaInvalide),
        (
            "/v1/audit/associe.rfc/pas-un-uuid/verification",
            CodeRefus::FluxInconnu,
        ),
    ] {
        let (s, r) = envoyer(&a, TestRequest::get().uri(uri).insert_header(auth.clone())).await;
        assert_eq!(s.as_u16(), statut_attendu(attendu), "{uri}");
        assert_eq!(
            serde_json::from_slice::<Value>(&r).unwrap(),
            corps_refus(attendu)
        );
    }
    for uri in [
        "/v1/faits",
        &format!("/v1/audit/associe.rfc/{p}/verification"),
    ] {
        let (s, _) = envoyer(&a, TestRequest::get().uri(uri)).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED, "{uri}");
    }
}
