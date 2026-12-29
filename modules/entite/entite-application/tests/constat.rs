//! Story E3.2, cas d'usage : constater le résultat et clore, sans calcul (FR-E12, FR-E13, FR-E03 ; NFR-E01,
//! NFR-E03, NFR-E04, NFR-E09 ; SEC-010, SEC-011, SEC-014 à SEC-017, SEC-019, SEC-021 ; table des refus R-1 à
//! R-5, R-8, R-10, R-13, R-20, R-25, R-26). Chaque refus vérifie que rien n'est écrit, dans aucun flux.
//!
//! Chaque cas est jugé, même quand un autre du même test est faux ([`Cas`]).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

mod commun;

use std::sync::Arc;
use std::sync::atomic::Ordering;

use chrono::Duration;
use commun::{
    Banc, CONSTATER, CONSTITUER, Cas, Constituee, Issue, PORTEE_CONSTATER, PORTEE_PROPOSER,
    PORTEE_VOTER, PROPOSER_DECISION, VOTER, acceptee, commande, consentir, id, illisible, issue,
    maintenant, proposer, reference, refus, rejouee,
};
use entite_application::portees::{acte_de, fait_de};
use entite_application::{Emetteur, ErreurCommande, Politique, ServiceEntite};
use entite_domain::{
    DecisionOrgane, ErreurDomaine, EtatDecision, MandatId, QualiteId, ResultatDecision, Titre,
};
use kongruenz_contrat as contrat;
use kongruenz_contrat::{CodeRefus, TypeMessage as T};
use kongruenz_kernel::audit::Verdict;
use kongruenz_kernel::enveloppe::NatureActeur::{self, Agent, Personne, Service};
use kongruenz_kernel::enveloppe::{Enveloppe, SessionId};
use kongruenz_kernel::event_store::Version;
use kongruenz_kernel::habilitation::Niveau;
use kongruenz_kernel::revocation::{Deconnexion, Revocations};
use kongruenz_kernel::time::{FixedClock, OccurredAt};
use serde_json::{Value, json};
use uuid::Uuid;

const RESULTATS: [(&str, ResultatDecision); 3] = [
    ("adoptee", ResultatDecision::Adoptee),
    ("rejetee", ResultatDecision::Rejetee),
    ("sans_suite", ResultatDecision::SansSuite),
];

/// Les trois portées de la décision.
const PORTEES: [&str; 3] = [PORTEE_PROPOSER, PORTEE_VOTER, PORTEE_CONSTATER];

/// Les décisions de l'entité, relues de la chaîne ; l'erreur si elle ne se relit pas.
async fn relues(b: &Banc, x: &Constituee) -> Result<Vec<DecisionOrgane>, ErreurCommande> {
    let lue = b.service.entite(x.entite).await?;
    Ok(lue.unwrap().decisions().to_vec())
}

/// L'état de chaque décision, dans l'ordre.
async fn etats(b: &Banc, x: &Constituee) -> Result<Vec<EtatDecision>, ErreurCommande> {
    Ok(relues(b, x).await?.iter().map(|d| d.etat).collect())
}

/// Une décision close sur `resultat`, à la version `version`, sous `titre`.
fn close(resultat: ResultatDecision, titre: &Value, version: u64) -> EtatDecision {
    let id = Uuid::parse_str(titre["id"].as_str().unwrap()).unwrap();
    EtatDecision::Close(entite_domain::Constat {
        resultat,
        titre: if titre["type"] == "mandat" {
            Titre::Mandat(MandatId::from_uuid(id))
        } else {
            Titre::QualiteDeMembre(QualiteId::from_uuid(id))
        },
        constate_en: Version(version),
    })
}

/// 1 soumet une décision à l'assemblée générale ; rend son identifiant.
async fn a_l_assemblee(b: &Banc, x: &Constituee) -> Value {
    let c = x.proposer(&x.assemblee, &x.membre(1), &reference());
    b.executer(&c, &b.titulaire(1).await).await.unwrap();
    c["charge"]["decision_id"].clone()
}

/// La même, à l'administration, sous le mandat de 1.
async fn a_l_administration(b: &Banc, x: &Constituee) -> Value {
    let c = x.proposer(&x.administration, &x.administrateur(1), &reference());
    b.executer(&c, &b.titulaire(1).await).await.unwrap();
    c["charge"]["decision_id"].clone()
}

/// 1 clôt `decision`, de l'assemblée générale, `adoptee`. Au rouge, rien ne se clôt : le test continue, et
/// chacun de ses cas se voit.
async fn clore(b: &Banc, x: &Constituee, decision: &Value) {
    let c = x.constater(decision, &x.membre(1), "adoptee");
    let _ = b.executer(&c, &b.constatant(1).await).await;
}

// @happy — flux 2 du PRD, FR-E12, S1 : 1 propose à l'administration, 1 et 2 votent pour, 2 constate `adoptee`
// sous son mandat. La décision est close, avec ses deux voix ; le fait du constat porte la charge de sa
// commande, l'acteur du jeton et la date du serveur ; la chaîne est intacte.
#[tokio::test]
async fn flux_2_decision_complete_close_adoptee() {
    let b = Banc::new();
    let x = b.constituee().await;
    let (p1, p2, c2) = (
        b.titulaire(1).await,
        b.titulaire(2).await,
        b.constatant(2).await,
    );
    let (m1, m2) = (x.administrateur(1), x.administrateur(2));
    let propose = x.proposer(&x.administration, &m1, &reference());
    let d = &propose["charge"]["decision_id"];
    let constat = x.constater(d, &m2, "adoptee");
    let mut cas = Cas::default();
    for (version, nom, c, qui) in [
        (5, "proposer", &propose, &p1),
        (6, "1 vote pour", &x.voter(d, &m1, "pour"), &p1),
        (7, "2 vote pour", &x.voter(d, &m2, "pour"), &p2),
        (8, "constater", &constat, &c2),
    ] {
        cas.juger(nom, &b.jouer(c, qui).await, &acceptee(version));
    }
    let lues = relues(&b, &x).await.map(|d| (d[0].etat, d[0].voix.len()));
    let attendue = close(ResultatDecision::Adoptee, &m2, 8);
    cas.juger("close, avec ses voix", &lues, &Ok((attendue, 2)));
    let entrees = b.flux_de(x.entite).await;
    let fait = entrees.last().unwrap();
    let env = &fait.enveloppe;
    cas.juger(
        "type, acteur, jeton et date du fait",
        &(
            T::depuis_noyau(env.type_message()),
            env.acteur(),
            env.jeton_id(),
            env.survenu_le(),
        ),
        &(
            Some(T::EntiteResultatConstate),
            &c2.acteur,
            &c2.jeton_id,
            maintenant(),
        ),
    );
    let charge: Value = serde_json::from_slice(&fait.charge).unwrap();
    cas.juger("charge du fait", &charge, &constat["charge"]);
    let verdict = b.verdict(x.entite).await;
    let intacte = matches!(verdict, Verdict::Intacte { entrees: 8, .. });
    cas.juger(&format!("huit entrées : {verdict:?}"), &intacte, &true);
    cas.fin();
}

// @happy — flux 6 du PRD, FR-E13, S6 : une voix pour, une voix contre. Rien ne tranche : la décision reste
// proposée jusqu'à ce que 1 constate `sans_suite`.
#[tokio::test]
async fn flux_6_partage_clos_sans_suite() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = a_l_administration(&b, &x).await;
    for (n, voix) in [(1, "pour"), (2, "contre")] {
        let c = x.voter(&d, &x.administrateur(n), voix);
        let qui = b.titulaire(u32::try_from(n).unwrap()).await;
        b.executer(&c, &qui).await.unwrap();
    }
    let mut cas = Cas::default();
    let partage = etats(&b, &x).await;
    cas.juger("partage", &partage, &Ok(vec![EtatDecision::Proposee]));
    let m1 = x.administrateur(1);
    let rendu = b
        .jouer(&x.constater(&d, &m1, "sans_suite"), &b.constatant(1).await)
        .await;
    cas.juger("constater", &rendu, &acceptee(8));
    let attendue = close(ResultatDecision::SansSuite, &m1, 8);
    cas.juger("close", &etats(&b, &x).await, &Ok(vec![attendue]));
    cas.fin();
}

// @edge — FR-E13, I-12, NFR-E09, Q5 : ni quorum ni majorité. Aucune voix, une voix pour sur deux titulaires, ou
// deux voix contre : chacun des trois résultats est accepté et se relit tel quel.
#[tokio::test]
async fn fr_e13_resultat_accepte_quelles_que_soient_les_voix() {
    let mut cas = Cas::default();
    for (nom, voix) in [
        ("aucune voix", &[][..]),
        ("une pour sur deux", &["pour"]),
        ("deux contre", &["contre", "contre"]),
    ] {
        for (texte, resultat) in RESULTATS {
            let b = Banc::new();
            let x = b.constituee().await;
            let d = a_l_administration(&b, &x).await;
            for (n, v) in (1..).zip(voix) {
                let qui = b.titulaire(n).await;
                let c = x.voter(&d, &x.administrateur(n as usize), v);
                b.executer(&c, &qui).await.unwrap();
            }
            let version = 6 + voix.len() as u64;
            let m2 = x.administrateur(2);
            let c = x.constater(&d, &m2, texte);
            let rendu = b.jouer(&c, &b.constatant(2).await).await;
            cas.juger(&format!("{nom}, {texte}"), &rendu, &acceptee(version));
            cas.juger(
                &format!("{nom}, {texte}, relu"),
                &etats(&b, &x).await,
                &Ok(vec![close(resultat, &m2, version)]),
            );
        }
    }
    cas.fin();
}

// @edge — FR-E13, FR-E03, I-6, I-12 : le silence ne tranche rien. Toutes les voix exprimées pour, une autre
// décision close, un constat d'agent refusé, puis dix ans : la première reste `proposee`, et se constate encore.
#[tokio::test]
async fn fr_e13_le_silence_ne_tranche_rien() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = a_l_assemblee(&b, &x).await;
    let mut cas = Cas::default();
    for n in 1..=3 {
        let qui = b.titulaire(n).await;
        let c = x.voter(&d, &x.membre(n as usize), "pour");
        b.executer(&c, &qui).await.unwrap();
    }
    let autre = a_l_assemblee(&b, &x).await;
    let c = x.constater(&autre, &x.membre(2), "rejetee");
    let rendu = b.jouer(&c, &b.constatant(2).await).await;
    cas.juger("clore une autre décision", &rendu, &acceptee(10));
    let agent = b.emetteur(1, Agent, &PORTEES).await;
    let c = x.constater(&d, &x.membre(1), "adoptee");
    let rendu = b.jouer(&c, &agent).await;
    cas.juger(
        "constat d'un agent",
        &rendu,
        &refus(CodeRefus::ActeurNonHumain),
    );
    let dix_ans = OccurredAt(maintenant().0 + Duration::days(3650));
    let plus_tard = ServiceEntite::new(
        b.magasin.clone(),
        b.habilitations.clone(),
        b.revocations.clone(),
        b.signataire.clone(),
        Arc::new(FixedClock::new(dix_ans)),
        Politique::default(),
    )
    .unwrap();
    let lue = plus_tard.entite(x.entite).await.map(|e| {
        let lue = e.unwrap();
        (lue.decisions()[0].etat, lue.decisions()[0].voix.len())
    });
    cas.juger("dix ans après", &lue, &Ok((EtatDecision::Proposee, 3)));
    let qui = b
        .emetteur_retouche(3, Personne, &[PORTEE_CONSTATER], |h| {
            h.emis_le = dix_ans;
            h.expire_le = OccurredAt(dix_ans.0 + Duration::seconds(300));
        })
        .await;
    let c = x.constater(&d, &x.membre(3), "sans_suite");
    let rendu = b.jouer_par(&plus_tard, &c, &qui).await;
    cas.juger("constater dix ans après", &rendu, &acceptee(11));
    cas.fin();
}

/// Une décision de l'assemblée générale, et deux commandes concurrentes : celle de 1 est lue, puis celle de 2
/// passe en entier avant qu'elle n'écrive. Rend les deux rendus (1, puis 2), puis celui du renvoi de 1.
async fn course(b: &Arc<Banc>, c1: &Value, c2: &Value) -> [Issue; 3] {
    let p1 = b.emetteur(1, Personne, &PORTEES).await;
    let p2 = b.emetteur(2, Personne, &PORTEES).await;
    let rival = Arc::new(std::sync::Mutex::new(None));
    let (recu, b2, e2, c2) = (rival.clone(), b.clone(), p2.clone(), c2.clone());
    // Première lecture : le message déjà traité ; deuxième : le flux de l'entité.
    b.magasin.intercaler(
        2,
        Box::pin(async move {
            let r = b2.executer(&c2, &e2).await;
            *recu.lock().unwrap() = Some(r);
        }),
    );
    let un = b.executer(c1, &p1).await;
    let deux = rival.lock().unwrap().take();
    let renvoi = b.executer(c1, &p1).await;
    let deux = deux.unwrap_or(Err(ErreurCommande::Magasin));
    [issue(&un, &p1), issue(&deux, &p2), issue(&renvoi, &p1)]
}

// @edge — R-20, R-25, SEC-016 : deux constats concurrents. Un seul gagne ; l'autre reçoit `conflit_de_version`,
// puis `objet_clos` au renvoi, même s'il constatait le même résultat. Le constat gardé est celui du gagnant.
#[tokio::test]
async fn r25_deux_constats_concurrents_un_seul_gagne() {
    let mut cas = Cas::default();
    for (un, deux, garde) in [
        ("adoptee", "rejetee", ResultatDecision::Rejetee),
        ("rejetee", "adoptee", ResultatDecision::Adoptee),
        ("adoptee", "adoptee", ResultatDecision::Adoptee),
    ] {
        let b = Arc::new(Banc::new());
        let x = b.constituee().await;
        let d = a_l_assemblee(&b, &x).await;
        let (c1, c2) = (
            x.constater(&d, &x.membre(1), un),
            x.constater(&d, &x.membre(2), deux),
        );
        let avant = b.magasin.ecritures();
        let rendus = course(&b, &c1, &c2).await;
        let nom = format!("{un} contre {deux}");
        cas.juger(
            &nom,
            &rendus,
            &[
                Issue::Refusee(CodeRefus::ConflitDeVersion),
                Issue::Acquittee {
                    version: 6,
                    doublon: false,
                },
                Issue::Refusee(CodeRefus::ObjetClos),
            ],
        );
        let apres = b.magasin.ecritures();
        cas.juger(
            &format!("{nom}, écritures"),
            &(apres.0 - avant.0, apres.1 - avant.1),
            &(1, 1),
        );
        let attendue = close(garde, &x.membre(2), 6);
        cas.juger(
            &format!("{nom}, gardé"),
            &etats(&b, &x).await,
            &Ok(vec![attendue]),
        );
    }
    cas.fin();
}

// @edge @security — R-20, R-25, SEC-016 : une voix et un constat concurrents. La voix lue avant la clôture ne
// passe pas après elle : `conflit_de_version`, puis `objet_clos`. Le constat lu avant une voix est refusé
// `conflit_de_version` ; renvoyé, il passe, et la voix reste comptée.
#[tokio::test]
async fn sec_016_voix_et_constat_concurrents() {
    use CodeRefus::{ConflitDeVersion, ObjetClos};
    let accepte = |version| Issue::Acquittee {
        version,
        doublon: false,
    };
    let mut cas = Cas::default();
    for (nom, voix_d_abord, renvoi, voix, version) in [
        ("voix", true, Issue::Refusee(ObjetClos), 0, 6),
        ("constat", false, accepte(7), 1, 7),
    ] {
        let b = Arc::new(Banc::new());
        let x = b.constituee().await;
        let d = a_l_assemblee(&b, &x).await;
        let (un, deux) = (x.membre(1), x.membre(2));
        let (c1, c2, constatant) = if voix_d_abord {
            (
                x.voter(&d, &un, "contre"),
                x.constater(&d, &deux, "adoptee"),
                &deux,
            )
        } else {
            (
                x.constater(&d, &un, "adoptee"),
                x.voter(&d, &deux, "contre"),
                &un,
            )
        };
        let rendus = course(&b, &c1, &c2).await;
        cas.juger(
            &format!("{nom} devancé"),
            &rendus,
            &[Issue::Refusee(ConflitDeVersion), accepte(6), renvoi],
        );
        let lue = relues(&b, &x).await.map(|d| (d[0].etat, d[0].voix.len()));
        let attendue = close(ResultatDecision::Adoptee, constatant, version);
        cas.juger(&format!("{nom} devancé, relu"), &lue, &Ok((attendue, voix)));
    }
    cas.fin();
}

// @edge — NFR-E04 : le même constat, renvoyé sous le même message par la même personne, rend l'accusé d'origine
// marqué doublon, jamais `objet_clos` ; envoyé 100 fois en concurrence, il laisse un fait.
#[tokio::test]
async fn nfr_e04_constat_rejoue_un_seul_fait() {
    let b = Arc::new(Banc::new());
    let x = b.constituee().await;
    let p1 = b.constatant(1).await;
    let mut cas = Cas::default();
    let d = a_l_assemblee(&b, &x).await;
    let c = x.constater(&d, &x.membre(1), "adoptee");
    cas.juger("premier envoi", &b.jouer(&c, &p1).await, &acceptee(6));
    for nom in ["premier renvoi", "second renvoi"] {
        cas.juger(nom, &b.jouer(&c, &p1).await, &rejouee(6));
    }
    let renouvele = b.constatant(1).await;
    let rendu = b.jouer(&c, &renouvele).await;
    cas.juger("sous un jeton renouvelé", &rendu, &rejouee(6));

    let d = a_l_assemblee(&b, &x).await;
    let version = b.flux_de(x.entite).await.len() as u64 + 1;
    let c = x.constater(&d, &x.membre(1), "rejetee");
    let avant = b.magasin.ecritures();
    let mut taches = tokio::task::JoinSet::new();
    for _ in 0..100 {
        let (b, c, qui) = (b.clone(), c.clone(), p1.clone());
        taches.spawn(async move { issue(&b.executer(&c, &qui).await, &qui) });
    }
    let rendus = taches.join_all().await;
    let compte = |doublon| {
        let voulu = Issue::Acquittee { version, doublon };
        rendus.iter().filter(|r| **r == voulu).count()
    };
    let apres = b.magasin.ecritures();
    cas.juger(
        "cent envois : neuf, doublons",
        &(compte(false), compte(true)),
        &(1, 99),
    );
    cas.juger(
        "cent envois : écritures",
        &(apres.0 - avant.0, apres.1 - avant.1),
        &(1, 1),
    );
    cas.fin();
}

// @edge — I-11, FR-E12 : corriger une décision close est une nouvelle décision, dont `corrige` cite la première.
// Elle se vote et se clôt sur un autre résultat ; la première se relit inchangée.
#[tokio::test]
async fn i11_correction_par_une_nouvelle_decision() {
    let b = Banc::new();
    let x = b.constituee().await;
    let p1 = b.emetteur(1, Personne, &PORTEES).await;
    let (q1, d) = (x.membre(1), a_l_assemblee(&b, &x).await);
    let mut correction = x.proposer(&x.assemblee, &q1, &reference());
    correction["charge"]["corrige"] = d.clone();
    let d2 = &correction["charge"]["decision_id"];
    let mut cas = Cas::default();
    for (version, nom, c) in [
        (6, "clore la première", x.constater(&d, &q1, "adoptee")),
        (7, "proposer la correction", correction.clone()),
        (8, "voter la correction", x.voter(d2, &q1, "contre")),
        (9, "clore la correction", x.constater(d2, &q1, "rejetee")),
    ] {
        cas.juger(nom, &b.jouer(&c, &p1).await, &acceptee(version));
    }
    let lues = relues(&b, &x).await.map(|l| {
        l.iter()
            .map(|d| {
                (
                    d.etat,
                    d.corrige.map(|c| json!(c.to_string())),
                    d.voix.len(),
                )
            })
            .collect::<Vec<_>>()
    });
    let attendues = vec![
        (close(ResultatDecision::Adoptee, &q1, 6), None, 0),
        (close(ResultatDecision::Rejetee, &q1, 9), Some(d), 1),
    ];
    cas.juger("relues", &lues, &Ok(attendues));
    cas.fin();
}

// @negative @security — flux 4 du PRD, R-20, I-11, SEC-016 : sur une décision close, sous des messages neufs,
// toute voix et tout second constat sont refusés `objet_clos` : ni la même voix renvoyée, ni le même constat ne
// passent pour des doublons. Sans titre, la voix est refusée `sans_titre`. Une voix acceptée avant la clôture,
// rejouée après elle sous son propre message, rend encore son accusé (NFR-E04). Le résultat ne change pas.
#[tokio::test]
async fn flux_4_sec_016_ni_voix_ni_second_constat_apres_la_cloture() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = a_l_assemblee(&b, &x).await;
    let (q1, q2) = (x.membre(1), x.membre(2));
    let p1 = b.emetteur(1, Personne, &PORTEES).await;
    let p2 = b.emetteur(2, Personne, &PORTEES).await;
    let p9 = b.emetteur(9, Personne, &PORTEES).await;
    let premiere = x.voter(&d, &q1, "pour");
    b.executer(&premiere, &p1).await.unwrap();
    let mut cas = Cas::default();
    let rendu = b.jouer(&x.constater(&d, &q1, "adoptee"), &p1).await;
    cas.juger("clore", &rendu, &acceptee(7));
    let rendu = b.jouer(&premiere, &p1).await;
    cas.juger("la voix d'avant, rejouée", &rendu, &rejouee(6));
    for (nom, qui, c, code) in [
        (
            "la même voix",
            &p1,
            x.voter(&d, &q1, "pour"),
            CodeRefus::ObjetClos,
        ),
        (
            "une autre valeur",
            &p1,
            x.voter(&d, &q1, "contre"),
            CodeRefus::ObjetClos,
        ),
        (
            "une première voix",
            &p2,
            x.voter(&d, &q2, "contre"),
            CodeRefus::ObjetClos,
        ),
        (
            "le même constat",
            &p1,
            x.constater(&d, &q1, "adoptee"),
            CodeRefus::ObjetClos,
        ),
        (
            "un autre résultat",
            &p1,
            x.constater(&d, &q1, "rejetee"),
            CodeRefus::ObjetClos,
        ),
        (
            "le constat d'un autre",
            &p2,
            x.constater(&d, &q2, "adoptee"),
            CodeRefus::ObjetClos,
        ),
        (
            "la voix de qui n'est rien",
            &p9,
            x.voter(&d, &q1, "pour"),
            CodeRefus::SansTitre,
        ),
    ] {
        cas.juger(nom, &b.jouer(&c, qui).await, &refus(code));
    }
    let lue = relues(&b, &x).await.map(|d| (d[0].etat, d[0].voix.len()));
    let attendue = close(ResultatDecision::Adoptee, &q1, 7);
    cas.juger("relue", &lue, &Ok((attendue, 1)));
    cas.fin();
}

// @negative — R-8, R-13 : constater, sous son titre, sur une entité inconnue, une décision inconnue, ou la
// décision d'une autre entité.
#[tokio::test]
async fn constater_sur_une_entite_ou_une_decision_inconnue_refuse() {
    let b = Banc::new();
    let (x, y) = (b.constituee().await, b.constituee().await);
    let (d, ailleurs) = (a_l_assemblee(&b, &x).await, a_l_assemblee(&b, &y).await);
    let p1 = b.constatant(1).await;
    let mut entite = x.constater(&d, &x.membre(1), "adoptee");
    entite["charge"]["entite_id"] = json!(id().to_string());
    let neuf = json!(id().to_string());
    let mut cas = Cas::default();
    for (nom, c) in [
        ("R-8 entité inconnue", entite),
        (
            "R-13 décision inconnue",
            x.constater(&neuf, &x.membre(1), "adoptee"),
        ),
        (
            "R-13 d'une autre entité",
            x.constater(&ailleurs, &x.membre(1), "adoptee"),
        ),
    ] {
        let rendu = b.jouer(&c, &p1).await;
        cas.juger(nom, &rendu, &refus(CodeRefus::ObjetInconnu));
    }
    cas.fin();
}

// @negative @security — SEC-015, R-10, I-9, décisions du PO du 2026-12-29 (le titre se juge avant tout autre
// défaut) : constater sous un titre inventé, celui d'autrui ou le sien d'un autre organe donne `sans_titre`, que
// la décision soit proposée, close ou inconnue. Sous un titre à soi, on apprend qu'elle est inconnue.
#[tokio::test]
async fn sec_015_constater_sans_titre_que_la_decision_existe_ou_non() {
    let b = Banc::new();
    let x = b.constituee().await;
    let (ag, adm) = (
        a_l_assemblee(&b, &x).await,
        a_l_administration(&b, &x).await,
    );
    let fermee = a_l_assemblee(&b, &x).await;
    clore(&b, &x, &fermee).await;
    let inconnue = json!(id().to_string());
    let invente = json!({ "type": "qualite_de_membre", "id": id().to_string() });
    let (p2, p9) = (b.constatant(2).await, b.constatant(9).await);
    let mut cas = Cas::default();
    for (etat, d) in [
        ("proposée", &ag),
        ("proposée à l'administration", &adm),
        ("close", &fermee),
        ("inconnue", &inconnue),
    ] {
        for (nom, qui, titre) in [
            ("9, titre inventé", &p9, &invente),
            ("9, qualité de 1", &p9, &x.membre(1)),
            ("9, mandat de 1", &p9, &x.administrateur(1)),
            ("2, qualité de 1", &p2, &x.membre(1)),
            ("2, mandat de 1", &p2, &x.administrateur(1)),
        ] {
            let rendu = b.jouer(&x.constater(d, titre, "adoptee"), qui).await;
            cas.juger(
                &format!("{etat}, {nom}"),
                &rendu,
                &refus(CodeRefus::SansTitre),
            );
        }
    }
    for (nom, d, titre, code) in [
        (
            "son mandat à l'assemblée",
            &ag,
            x.administrateur(2),
            CodeRefus::SansTitre,
        ),
        (
            "sa qualité à l'administration",
            &adm,
            x.membre(2),
            CodeRefus::SansTitre,
        ),
        (
            "son mandat, close",
            &fermee,
            x.administrateur(2),
            CodeRefus::SansTitre,
        ),
        (
            "sa qualité, inconnue",
            &inconnue,
            x.membre(2),
            CodeRefus::ObjetInconnu,
        ),
    ] {
        let rendu = b.jouer(&x.constater(d, &titre, "adoptee"), &p2).await;
        cas.juger(&format!("2, {nom}"), &rendu, &refus(code));
    }
    cas.fin();
}

// @negative @security — I-3, R-10, SEC-015, décision du PO du 2026-12-29 : dans une entité dont un fondateur n'a
// pas consenti, constater reçoit `sans_titre`, sous la qualité comme sous le mandat annoncés.
#[tokio::test]
async fn i3_entite_en_constitution_aucun_constat() {
    let b = Banc::new();
    let e = id();
    let c = proposer(e, &[1, 2]);
    let f1 = b.fondateur(1).await;
    b.executer(&c, &f1).await.unwrap();
    b.executer(&consentir(e), &f1).await.unwrap();
    let charge = &c["charge"];
    let mandat = &charge["administrateurs_initiaux"][0]["mandat_id"];
    let p1 = b.constatant(1).await;
    let mut cas = Cas::default();
    for (genre, titre) in [
        ("qualite_de_membre", &charge["qualites"][0]),
        ("mandat", mandat),
    ] {
        let c = commande(
            CONSTATER,
            &json!({ "entite_id": e.to_string(), "decision_id": id().to_string(),
                     "titre": { "type": genre, "id": titre }, "resultat": "adoptee" }),
        );
        let rendu = b.jouer(&c, &p1).await;
        cas.juger(genre, &rendu, &refus(CodeRefus::SansTitre));
    }
    cas.fin();
}

// @security — flux 3 du PRD, SEC-014, NFR-E01, R-4, S2 : un agent ou un service, porteur des trois portées et
// sous l'identifiant même d'un membre, ne propose pas, ne vote pas, ne constate pas.
#[tokio::test]
async fn flux_3_sec_014_agent_et_service_refuses_sur_les_trois_actes() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = a_l_assemblee(&b, &x).await;
    let q1 = x.membre(1);
    let mut cas = Cas::default();
    for nature in [Agent, Service] {
        let machine = b.emetteur(1, nature, &PORTEES).await;
        for (nom, c) in [
            ("propose", x.proposer(&x.assemblee, &q1, &reference())),
            ("vote", x.voter(&d, &q1, "pour")),
            ("constate", x.constater(&d, &q1, "adoptee")),
        ] {
            let rendu = b.jouer(&c, &machine).await;
            cas.juger(
                &format!("{nature:?} {nom}"),
                &rendu,
                &refus(CodeRefus::ActeurNonHumain),
            );
        }
    }
    cas.fin();
}

// @security — SEC-014, R-2, C-4 : constater exige `entite:constater` et elle seule. `entite:voter` n'y suffit pas,
// ni toutes les autres ensemble ; `entite:constater` seule suffit, et ne permet ni de proposer ni de voter.
#[tokio::test]
async fn sec_014_constater_exige_sa_propre_portee() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = a_l_assemblee(&b, &x).await;
    let q1 = x.membre(1);
    let c = x.constater(&d, &q1, "adoptee");
    let mut cas = Cas::default();
    for portees in [
        &[][..],
        &[PORTEE_VOTER],
        &[PORTEE_PROPOSER],
        &[
            CONSTITUER,
            PORTEE_PROPOSER,
            PORTEE_VOTER,
            "entite:enregistrer",
        ],
    ] {
        let qui = b.emetteur(1, Personne, portees).await;
        let rendu = b.jouer(&c, &qui).await;
        cas.juger(
            &format!("constater sous {portees:?}"),
            &rendu,
            &refus(CodeRefus::HorsPortee),
        );
    }
    let p1 = b.constatant(1).await;
    for (nom, autre) in [
        ("proposer", x.proposer(&x.assemblee, &q1, &reference())),
        ("voter", x.voter(&d, &q1, "pour")),
    ] {
        let rendu = b.jouer(&autre, &p1).await;
        cas.juger(
            &format!("{nom} sous entite:constater"),
            &rendu,
            &refus(CodeRefus::HorsPortee),
        );
    }
    cas.juger("sous la sienne", &b.jouer(&c, &p1).await, &acceptee(6));
    cas.fin();
}

// @security — SEC-014, SEC-001 : les droits d'abord. Sans la portée, un constat que le domaine refuserait aussi
// rend `hors_portee` : ni l'entité, ni la décision, ni sa clôture ne se devinent, ni même un flux illisible.
#[tokio::test]
async fn sec_014_sans_portee_le_refus_ne_dit_rien() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = a_l_assemblee(&b, &x).await;
    let fermee = a_l_assemblee(&b, &x).await;
    clore(&b, &x, &fermee).await;
    let sans = b.emetteur(1, Personne, &[PORTEE_VOTER]).await;
    let q1 = x.membre(1);
    let mut ailleurs = x.constater(&d, &q1, "adoptee");
    ailleurs["charge"]["entite_id"] = json!(id().to_string());
    let mut cas = Cas::default();
    for (nom, c) in [
        ("entité inconnue", ailleurs),
        (
            "décision inconnue",
            x.constater(&json!(id().to_string()), &q1, "adoptee"),
        ),
        ("décision close", x.constater(&fermee, &q1, "adoptee")),
        ("titre d'autrui", x.constater(&d, &x.membre(2), "adoptee")),
    ] {
        let rendu = b.jouer(&c, &sans).await;
        cas.juger(nom, &rendu, &refus(CodeRefus::HorsPortee));
    }
    b.magasin.illisible.store(true, Ordering::SeqCst);
    let c = x.constater(&d, &q1, "adoptee");
    let rendu = b.jouer(&c, &sans).await;
    cas.juger("flux illisible", &rendu, &refus(CodeRefus::HorsPortee));
    let rendu = b.jouer(&c, &b.constatant(1).await).await;
    cas.juger("flux illisible, avec la portée", &rendu, &illisible());
    cas.fin();
}

// @security — SEC-001, NFR-E02, R-1 : jeton expiré ou session révoquée.
#[tokio::test]
async fn nfr_e02_constater_sous_un_jeton_expire_ou_revoque_refuse() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = a_l_assemblee(&b, &x).await;
    let c = x.constater(&d, &x.membre(1), "adoptee");
    let sid = || SessionId::try_from("sid-fictif-ferme").unwrap();
    let expire = b
        .emetteur_retouche(1, Personne, &[PORTEE_CONSTATER], |h| {
            h.expire_le = maintenant();
        })
        .await;
    let revoque = b
        .emetteur_retouche(1, Personne, &[PORTEE_CONSTATER], |h| {
            h.session = Some(sid());
        })
        .await;
    let borne = OccurredAt(maintenant().0 + Duration::seconds(1));
    b.revocations
        .revoquer(Deconnexion::new(None, Some(sid()), borne).unwrap())
        .await
        .unwrap();
    let mut cas = Cas::default();
    for (nom, qui, attendu) in [
        ("expiré", expire, refus(CodeRefus::JetonExpire)),
        ("révoqué", revoque, refus(CodeRefus::JetonRevoque)),
        ("valable", b.constatant(1).await, acceptee(6)),
    ] {
        cas.juger(nom, &b.jouer(&c, &qui).await, &attendu);
    }
    cas.fin();
}

// @security — SEC-017, R-3, FR-E20 : le plafond relu de l'agrégat vaut pour le constat. Sous un niveau requis de
// 2, un jeton de niveau 2 ne suffit pas au plafond 1, il suffit au plafond 2 ; un jeton de niveau 1, jamais.
#[tokio::test]
async fn sec_017_plafond_de_l_entite_applique_au_constat() {
    let b = Banc::new();
    let strict = b.service_exigeant(2);
    let (basse, haute) = (
        b.constituee_au_plafond(1).await,
        b.constituee_au_plafond(2).await,
    );
    let p1 = b.constatant(1).await;
    let faible = b
        .emetteur_retouche(1, Personne, &[PORTEE_CONSTATER], |h| h.niveau = Niveau(1))
        .await;
    let mut cas = Cas::default();
    for (nom, x, qui, attendu) in [
        (
            "plafond 1",
            &basse,
            &p1,
            refus(CodeRefus::NiveauInsuffisant),
        ),
        (
            "jeton faible",
            &haute,
            &faible,
            refus(CodeRefus::NiveauInsuffisant),
        ),
        ("plafond 2", &haute, &p1, acceptee(6)),
    ] {
        let c = {
            let x: &Constituee = x;
            // Une décision par entité : la même pour les deux cas du plafond 2.
            let d = match relues(&b, x).await.unwrap().first() {
                Some(d) => json!(d.decision_id.to_string()),
                None => a_l_assemblee(&b, x).await,
            };
            x.constater(&d, &x.membre(1), "adoptee")
        };
        cas.juger(nom, &b.jouer_par(&strict, &c, qui).await, &attendu);
    }
    cas.fin();
}

// @security — SEC-021, R-5 : la charge d'un des trois actes de la décision, recevable pour son propre type, est
// refusée `schema_invalide` sous un autre.
#[tokio::test]
async fn sec_021_charge_d_un_autre_acte_refusee() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = a_l_assemblee(&b, &x).await;
    let q1 = x.membre(1);
    let p1 = b.emetteur(1, Personne, &PORTEES).await;
    let constat = x.constater(&d, &q1, "adoptee");
    let mut cas = Cas::default();
    for (nom, type_, charge) in [
        (
            "proposition",
            CONSTATER,
            &x.proposer(&x.assemblee, &q1, &reference())["charge"],
        ),
        ("voix", CONSTATER, &x.voter(&d, &q1, "pour")["charge"]),
        (
            "constat pour proposer",
            PROPOSER_DECISION,
            &constat["charge"],
        ),
        ("constat pour voter", VOTER, &constat["charge"]),
    ] {
        let rendu = b.jouer(&commande(type_, charge), &p1).await;
        cas.juger(nom, &rendu, &refus(CodeRefus::SchemaInvalide));
    }
    cas.juger("la sienne", &b.jouer(&constat, &p1).await, &acceptee(6));
    cas.fin();
}

// @negative @security — SEC-021, I-2 : au repli aussi. Un fait signé et chaîné dont la charge est celle d'un autre
// acte, ou d'une autre entité, rend la chaîne illisible. Le même constat, sous son type et au nom de l'entité du
// flux, se relit.
#[tokio::test]
async fn sec_021_i2_constat_mal_forme_au_flux_le_rend_illisible() {
    let mut cas = Cas::default();
    for (nom, fait, resultat, etrangere, lisible) in [
        (
            "le constat, tel quel",
            T::EntiteResultatConstate,
            true,
            false,
            true,
        ),
        (
            "une voix dite constat",
            T::EntiteResultatConstate,
            false,
            false,
            false,
        ),
        (
            "un constat dit voix",
            T::EntiteVoixExprimee,
            true,
            false,
            false,
        ),
        (
            "une autre entité",
            T::EntiteResultatConstate,
            true,
            true,
            false,
        ),
    ] {
        let b = Banc::new();
        let x = b.constituee().await;
        let d = a_l_assemblee(&b, &x).await;
        let q1 = x.membre(1);
        let c = if resultat {
            x.constater(&d, &q1, "adoptee")
        } else {
            x.voter(&d, &q1, "pour")
        };
        let mut charge = c["charge"].clone();
        if etrangere {
            charge["entite_id"] = json!(id().to_string());
        }
        b.pousser(x.entite, fait, charge, 1).await;
        let attendu = if lisible {
            Ok(vec![close(ResultatDecision::Adoptee, &q1, 6)])
        } else {
            Err(ErreurCommande::ChaineIllisible)
        };
        cas.juger(nom, &etats(&b, &x).await, &attendu);
    }
    cas.fin();
}

// @security — SEC-019, I-16 : la charge d'un constat ne porte ni date, ni acteur, ni texte libre, ni décompte des
// voix. Verte dès le rouge : le contrat 0.5.0 (E0.2) la ferme déjà.
#[test]
fn sec_019_la_charge_du_constat_est_fermee() {
    let e = id().to_string();
    let charge = json!({ "entite_id": e, "decision_id": e, "resultat": "adoptee",
                         "titre": { "type": "mandat", "id": e } });
    let lue =
        |c: &Value| serde_json::from_value::<contrat::Commande>(commande(CONSTATER, c)).is_ok();
    let mut cas = Cas::default();
    cas.juger("sans champ en trop", &lue(&charge), &true);
    for champ in ["survenu_le", "acteur", "commentaire", "voix_pour"] {
        for chemin in ["", "/titre"] {
            let mut fautive = charge.clone();
            fautive.pointer_mut(chemin).unwrap()[champ] = json!("x");
            cas.juger(&format!("{chemin}/{champ}"), &lue(&fautive), &false);
        }
    }
    cas.fin();
}

// @security — NFR-E03, SEC-004, R-26 : signataire coupé, rien n'est écrit et la décision reste proposée ;
// rétabli, le même message passe.
#[tokio::test]
async fn r26_constater_sans_signataire_n_ecrit_rien() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = a_l_assemblee(&b, &x).await;
    let p1 = b.constatant(1).await;
    let c = x.constater(&d, &x.membre(1), "adoptee");
    let mut cas = Cas::default();
    b.signataire.coupe.store(true, Ordering::SeqCst);
    let rendu = b.jouer(&c, &p1).await;
    cas.juger("coupé", &rendu, &refus(CodeRefus::SignataireIndisponible));
    let lus = etats(&b, &x).await;
    cas.juger("coupé, relue", &lus, &Ok(vec![EtatDecision::Proposee]));
    b.signataire.coupe.store(false, Ordering::SeqCst);
    cas.juger("rétabli", &b.jouer(&c, &p1).await, &acceptee(6));
    cas.fin();
}

// @edge — table des refus, R-20 : le refus d'une décision close a son code du contrat.
#[test]
fn r20_objet_clos_a_son_code() {
    assert_eq!(
        ErreurCommande::Domaine(ErreurDomaine::ObjetClos).code(),
        Some(CodeRefus::ObjetClos)
    );
}

// @security — SEC-011, R-25 (décisions du PO du 2026-12-29) : sous un message déjà traité, une autre personne ou
// une autre demande reçoit `conflit_de_version`, jamais l'accusé : elle croirait son constat enregistré.
#[tokio::test]
async fn sec_011_constat_sous_un_message_connu_refuse() {
    let b = Banc::new();
    let x = b.constituee().await;
    let (d, autre) = (a_l_assemblee(&b, &x).await, a_l_assemblee(&b, &x).await);
    let q1 = x.membre(1);
    let p1 = b.emetteur(1, Personne, &PORTEES).await;
    let p2 = b.emetteur(2, Personne, &PORTEES).await;
    let p9 = b.emetteur(9, Personne, &PORTEES).await;
    let c = x.constater(&d, &q1, "adoptee");
    let mut cas = Cas::default();
    cas.juger("origine", &b.jouer(&c, &p1).await, &acceptee(7));
    for (nom, qui, envoi) in [
        ("commande exacte, par 2", &p2, c.clone()),
        ("commande exacte, par 9", &p9, c.clone()),
        (
            "le constat de 2",
            &p2,
            x.constater(&d, &x.membre(2), "adoptee"),
        ),
        ("autre résultat", &p1, x.constater(&d, &q1, "rejetee")),
        (
            "autre titre",
            &p1,
            x.constater(&d, &x.administrateur(1), "adoptee"),
        ),
        ("autre décision", &p1, x.constater(&autre, &q1, "adoptee")),
        ("autre acte", &p1, x.voter(&autre, &q1, "pour")),
    ] {
        let mut envoi = envoi;
        envoi["message_id"] = c["message_id"].clone();
        let rendu = b.jouer(&envoi, qui).await;
        cas.juger(nom, &rendu, &refus(CodeRefus::ConflitDeVersion));
    }
    cas.fin();
}

/// Les faits de résultat de tout le magasin : la nature de leur acteur.
fn natures_des_resultats(b: &Banc) -> Vec<NatureActeur> {
    b.magasin
        .entrees()
        .iter()
        .map(|e| &e.enveloppe)
        .filter(|e| T::depuis_noyau(e.type_message()) == Some(T::EntiteResultatConstate))
        .map(Enveloppe::nature_acteur)
        .collect()
}

/// Joue `c` par `e` : elle laisse une entrée si elle est acceptée, aucune sinon. Rien d'autre n'écrit.
async fn une_commande_un_fait(b: &Banc, cas: &mut Cas, nom: &str, c: &Value, e: &Emetteur) -> bool {
    let rendu = b.jouer(c, e).await;
    let acceptee = matches!(rendu.issue, Issue::Acquittee { doublon: false, .. });
    let attendu = usize::from(acceptee);
    cas.juger(
        &format!("{nom}, écritures"),
        &rendu.ecrit,
        &(attendu, attendu),
    );
    acceptee
}

// @security — SEC-010 étendu, I-1, I-12 : un résultat ne naît que du constat d'une personne. Dans la table
// commande → fait, `ConstaterResultat` seule produit `ResultatConstate`, et aucun fait ne se soumet comme
// commande. Tous les titulaires ayant voté pour, un agent et un service ayant tenté de constater, aucun fait de
// résultat n'existe ; après le constat de 1, il y en a un seul, d'une personne.
#[tokio::test]
async fn aucun_fait_de_resultat_sans_constat_humain() {
    let mut cas = Cas::default();
    let productrices: Vec<_> = T::TOUS
        .into_iter()
        .filter(|t| acte_de(*t).map(fait_de) == Some(T::EntiteResultatConstate))
        .collect();
    cas.juger("table", &productrices, &vec![T::EntiteConstaterResultat]);

    let b = Banc::new();
    let x = b.constituee().await;
    let d = a_l_administration(&b, &x).await;
    let constat = |n| x.constater(&d, &x.administrateur(n), "adoptee");
    for n in [1, 2] {
        let qui = b.titulaire(u32::try_from(n).unwrap()).await;
        let c = x.voter(&d, &x.administrateur(n), "pour");
        let votee = une_commande_un_fait(&b, &mut cas, &format!("voix de {n}"), &c, &qui).await;
        cas.juger(&format!("voix de {n}"), &votee, &true);
    }
    for nature in [Agent, Service] {
        let machine = b.emetteur(1, nature, &PORTEES).await;
        let nom = format!("constat d'un {nature:?}");
        let passee = une_commande_un_fait(&b, &mut cas, &nom, &constat(1), &machine).await;
        cas.juger(&nom, &passee, &false);
    }
    cas.juger("avant le constat", &natures_des_resultats(&b), &vec![]);
    let p1 = b.emetteur(1, Personne, &PORTEES).await;
    let soumis = commande("entite.entite.ResultatConstate", &constat(1)["charge"]);
    cas.juger(
        "le fait soumis comme commande",
        &b.jouer(&soumis, &p1).await,
        &refus(CodeRefus::VocabulaireIncompatible),
    );
    let passee = une_commande_un_fait(&b, &mut cas, "constat de 1", &constat(1), &p1).await;
    cas.juger("constat de 1", &passee, &true);
    let natures = natures_des_resultats(&b);
    cas.juger("après le constat", &natures, &vec![Personne]);
    cas.fin();
}
