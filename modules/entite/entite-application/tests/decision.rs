//! Story E3.1, cas d'usage : proposer une décision et voter sous son titre (FR-E10, FR-E11 ; NFR-E01,
//! NFR-E03, NFR-E04 ; SEC-014 à SEC-017, SEC-019, SEC-021 ; table des refus R-2 à R-5, R-8, R-10, R-13
//! à R-15, R-17 à R-19, R-21, R-25, R-26). Chaque refus vérifie que rien n'est écrit, dans aucun flux.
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
    Banc, CONSTITUER, Constituee, PORTEE_PROPOSER, PORTEE_VOTER, PROPOSER_DECISION, VOTER,
    commande, consentir, id, maintenant, personne, proposer, recue_le, reference,
};
use entite_application::{Emetteur, ErreurCommande};
use entite_domain::{
    DecisionOrgane, EtatDecision, Forme, MandatId, Objet, OrganeId, Pays, QualiteId, Titre,
    TypeForme, ValeurVoix,
};
use kongruenz_contrat as contrat;
use kongruenz_contrat::{CodeRefus, TypeMessage};
use kongruenz_kernel::audit::Verdict;
use kongruenz_kernel::enveloppe::NatureActeur::{Agent, Personne, Service};
use kongruenz_kernel::enveloppe::{ActeurId, SessionId};
use kongruenz_kernel::habilitation::Niveau;
use kongruenz_kernel::revocation::{Deconnexion, Revocations};
use kongruenz_kernel::time::OccurredAt;
use serde_json::{Value, json};
use uuid::Uuid;

/// Les décisions de l'entité, relues de la chaîne.
async fn decisions(b: &Banc, x: &Constituee) -> Vec<DecisionOrgane> {
    b.service
        .entite(x.entite)
        .await
        .unwrap()
        .unwrap()
        .decisions()
        .to_vec()
}

/// La personne 1 soumet une décision d'objet `reference` à l'assemblée générale ; rend son identifiant.
async fn decision_a_l_assemblee(b: &Banc, x: &Constituee) -> Value {
    let c = x.proposer(&x.assemblee, &x.membre(1), &reference());
    b.executer(&c, &b.titulaire(1).await).await.unwrap();
    c["charge"]["decision_id"].clone()
}

/// La même, à l'administration, sous le mandat de 1.
async fn decision_a_l_administration(b: &Banc, x: &Constituee) -> Value {
    let c = x.proposer(&x.administration, &x.administrateur(1), &reference());
    b.executer(&c, &b.titulaire(1).await).await.unwrap();
    c["charge"]["decision_id"].clone()
}

/// Une des deux commandes de la story, recevable de 1 dans l'état courant, et son nom.
fn les_deux(x: &Constituee, decision: &Value) -> [(Value, &'static str); 2] {
    [
        (
            x.proposer(&x.assemblee, &x.membre(1), &reference()),
            PROPOSER_DECISION,
        ),
        (x.voter(decision, &x.membre(1), "pour"), VOTER),
    ]
}

// @happy — FR-E10, FR-E11, S2 : 1 propose sous son mandat, 1 et 2 votent sous le leur. La décision se
// relit `proposee`, avec deux voix ; chaque fait porte la charge de sa commande, l'acteur du jeton et la
// date du serveur ; la chaîne est intacte.
#[tokio::test]
async fn proposer_puis_deux_voix_tracees() {
    use TypeMessage as T;
    let b = Banc::new();
    let x = b.constituee().await;
    let (p1, p2) = (b.titulaire(1).await, b.titulaire(2).await);
    let proposition = x.proposer(&x.administration, &x.administrateur(1), &reference());
    let decision = &proposition["charge"]["decision_id"];
    let commandes = [
        (proposition.clone(), &p1, T::EntiteDecisionProposee),
        (
            x.voter(decision, &x.administrateur(1), "pour"),
            &p1,
            T::EntiteVoixExprimee,
        ),
        (
            x.voter(decision, &x.administrateur(2), "contre"),
            &p2,
            T::EntiteVoixExprimee,
        ),
    ];
    for (rang, (c, qui, _)) in commandes.iter().enumerate() {
        let a = b.executer(c, qui).await.unwrap();
        assert_eq!(a.flux_type, contrat::FluxType::Entite);
        assert_eq!(a.flux_id.as_str(), x.entite.to_string());
        assert_eq!((a.version.get(), a.doublon), (rang as u64 + 5, false));
    }
    let lues = decisions(&b, &x).await;
    assert_eq!(lues.len(), 1);
    assert_eq!(json!(lues[0].decision_id.to_string()), *decision);
    assert_eq!(json!(lues[0].organe_id.to_string()), x.administration);
    assert_eq!(lues[0].etat, EtatDecision::Proposee);
    let voix: Vec<_> = lues[0].voix.iter().map(|v| v.valeur).collect();
    assert_eq!(voix, [ValeurVoix::Pour, ValeurVoix::Contre]);

    let entrees = b.flux_de(x.entite).await;
    for (entree, (c, qui, fait)) in entrees[4..].iter().zip(&commandes) {
        let env = &entree.enveloppe;
        assert_eq!(T::depuis_noyau(env.type_message()), Some(*fait));
        assert_eq!(env.acteur(), &qui.acteur);
        assert_eq!(env.jeton_id(), &qui.jeton_id);
        assert_ne!(maintenant(), recue_le());
        assert_eq!(env.survenu_le(), maintenant());
        assert_eq!(
            serde_json::from_slice::<Value>(&entree.charge).unwrap(),
            c["charge"]
        );
    }
    let verdict = b.verdict(x.entite).await;
    assert!(
        matches!(verdict, Verdict::Intacte { entrees: 7, .. }),
        "{verdict:?}"
    );
}

/// Un UUID d'une charge, relu.
fn uuid(v: &Value) -> Uuid {
    Uuid::parse_str(v.as_str().unwrap()).unwrap()
}

// @happy — FR-E10 : une proposition de chacun des sept objets, dans un état où elle est exécutable.
// Chacun se relit de la chaîne dans son type fermé, champ à champ.
#[tokio::test]
async fn une_proposition_de_chacun_des_sept_objets() {
    let b = Banc::new();
    let x = b.constituee().await;
    let p1 = b.titulaire(1).await;
    let (q9, m3) = (json!(id().to_string()), json!(id().to_string()));
    let acteur = |n| ActeurId::try_from(personne(n)).unwrap();
    let administration = OrganeId::from_uuid(uuid(&x.administration));
    let cas = [
        (
            json!({ "type": "admettre_membre", "personne": personne(9), "qualite_id": q9 }),
            Objet::AdmettreMembre {
                personne: acteur(9),
                qualite_id: QualiteId::from_uuid(uuid(&q9)),
            },
        ),
        (
            json!({ "type": "retirer_membre", "qualite_id": x.qualite(2) }),
            Objet::RetirerMembre {
                qualite_id: QualiteId::from_uuid(uuid(&x.qualite(2))),
            },
        ),
        (
            json!({ "type": "ouvrir_mandat", "organe_id": x.administration,
                    "personne": personne(3), "mandat_id": m3 }),
            Objet::OuvrirMandat {
                organe_id: administration,
                personne: acteur(3),
                mandat_id: MandatId::from_uuid(uuid(&m3)),
            },
        ),
        (
            json!({ "type": "clore_mandat", "mandat_id": x.mandat(2) }),
            Objet::CloreMandat {
                mandat_id: MandatId::from_uuid(uuid(&x.mandat(2))),
            },
        ),
        (
            json!({ "type": "reecrire_forme", "forme": { "pays": "be", "type": "asbl" } }),
            Objet::ReecrireForme {
                forme: Forme {
                    pays: Pays::Be,
                    type_forme: TypeForme::Asbl,
                },
            },
        ),
        (
            json!({ "type": "durcir_plafond", "organe_id": x.administration, "plafond": 2 }),
            Objet::DurcirPlafond {
                organe_id: administration,
                plafond: Niveau(2),
            },
        ),
        (reference(), Objet::Reference),
    ];
    for (objet, _) in &cas {
        let c = x.proposer(&x.assemblee, &x.membre(1), objet);
        let a = b.executer(&c, &p1).await;
        assert!(a.is_ok(), "{objet} : {a:?}");
    }
    let lus: Vec<_> = decisions(&b, &x)
        .await
        .into_iter()
        .map(|d| d.objet)
        .collect();
    assert_eq!(lus, cas.map(|(_, attendu)| attendu));
}

// @edge — FR-E10 : `corrige` se relit de la chaîne ; sans lui, la décision ne corrige rien.
#[tokio::test]
async fn decision_corrigee_relue_de_la_chaine() {
    let b = Banc::new();
    let x = b.constituee().await;
    let premiere = decision_a_l_assemblee(&b, &x).await;
    let mut c = x.proposer(&x.administration, &x.administrateur(1), &reference());
    c["charge"]["corrige"] = premiere.clone();
    b.executer(&c, &b.titulaire(1).await).await.unwrap();
    let corrigees: Vec<_> = decisions(&b, &x)
        .await
        .iter()
        .map(|d| d.corrige.map(|y| *y.as_uuid()))
        .collect();
    assert_eq!(corrigees, [None, Some(uuid(&premiere))]);
}

// @edge — I-10 : la même valeur renvoyée sous un autre message rend l'accusé de la première voix,
// marqué doublon, sans entrée de plus.
#[tokio::test]
async fn i10_meme_voix_sous_un_autre_message_sans_effet() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = decision_a_l_assemblee(&b, &x).await;
    let p2 = b.titulaire(2).await;
    let premiere = b
        .executer(&x.voter(&d, &x.membre(2), "pour"), &p2)
        .await
        .unwrap();
    let avant = b.magasin.entrees().len();
    let seconde = b
        .executer(&x.voter(&d, &x.membre(2), "pour"), &p2)
        .await
        .unwrap();
    assert!(!premiere.doublon && seconde.doublon);
    assert_eq!(seconde.fait_id, premiere.fait_id);
    assert_eq!(b.magasin.entrees().len(), avant);
}

/// Envoie ensemble toutes les `commandes`, de `e`.
async fn ensemble(
    b: &Arc<Banc>,
    commandes: &[Value],
    e: &Emetteur,
) -> Vec<Result<contrat::Accuse, ErreurCommande>> {
    let mut taches = tokio::task::JoinSet::new();
    for c in commandes {
        let (b, c, e) = (b.clone(), c.clone(), e.clone());
        taches.spawn(async move { b.executer(&c, &e).await });
    }
    taches.join_all().await
}

// @edge — NFR-E04 : chacune des deux commandes, envoyée 100 fois en concurrence sous le même message,
// laisse un fait.
#[tokio::test]
async fn nfr_e04_cent_envois_du_meme_message_un_fait() {
    let b = Arc::new(Banc::new());
    let x = b.constituee().await;
    let p1 = b.titulaire(1).await;
    let d = decision_a_l_assemblee(&b, &x).await;
    for (c, cas) in les_deux(&x, &d) {
        let avant = b.magasin.ecritures();
        let accuses: Vec<_> = ensemble(&b, &vec![c; 100], &p1)
            .await
            .into_iter()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(accuses.iter().filter(|a| !a.doublon).count(), 1, "{cas}");
        assert!(accuses.iter().all(|a| a.fait_id == accuses[0].fait_id));
        assert_eq!(b.magasin.ecritures(), (avant.0 + 1, avant.1 + 1), "{cas}");
    }
}

// @edge — FR-E11, I-10 : la même voix sous 100 messages différents, en concurrence : un seul fait. Les
// autres envois sont des doublons ou des conflits de version ; renvoyés, tous rendent la même voix.
#[tokio::test]
async fn meme_voix_sous_cent_messages_un_fait() {
    let b = Arc::new(Banc::new());
    let x = b.constituee().await;
    let p2 = b.titulaire(2).await;
    let d = decision_a_l_assemblee(&b, &x).await;
    let avant = b.magasin.entrees().len();
    let commandes: Vec<_> = (0..100)
        .map(|_| x.voter(&d, &x.membre(2), "contre"))
        .collect();
    let rendus = ensemble(&b, &commandes, &p2).await;
    let neufs = rendus.iter().flatten().filter(|a| !a.doublon).count();
    assert_eq!(neufs, 1);
    for refus in rendus.iter().filter_map(|r| r.as_ref().err()) {
        assert_eq!(refus.code(), Some(CodeRefus::ConflitDeVersion));
    }
    let relus: Vec<_> = ensemble(&b, &commandes, &p2)
        .await
        .into_iter()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(
        relus
            .iter()
            .all(|a| a.doublon && a.fait_id == relus[0].fait_id)
    );
    assert_eq!(b.magasin.entrees().len(), avant + 1);
    assert_eq!(decisions(&b, &x).await[0].voix.len(), 1);
}

// @edge — R-25 : deux voix concurrentes de deux titres. L'une passe, l'autre reçoit
// `conflit_de_version` sans rien écrire ; renvoyée telle quelle, elle passe : deux voix.
#[tokio::test]
async fn r25_deux_voix_concurrentes_le_perdant_renvoie() {
    let b = Banc::new();
    let x = b.constituee().await;
    let (p1, p2) = (b.titulaire(1).await, b.titulaire(2).await);
    let d = decision_a_l_assemblee(&b, &x).await;
    let (c1, c2) = (
        x.voter(&d, &x.membre(1), "pour"),
        x.voter(&d, &x.membre(2), "contre"),
    );
    let avant = b.magasin.ecritures();
    let (r1, r2) = tokio::join!(b.executer(&c1, &p1), b.executer(&c2, &p2));
    assert!(r1.is_ok() != r2.is_ok(), "{r1:?} {r2:?}");
    assert_eq!(b.magasin.ecritures(), (avant.0 + 1, avant.1 + 1));
    let (refus, message, perdant) = if r1.is_ok() {
        (r2, &c2, &p2)
    } else {
        (r1, &c1, &p1)
    };
    assert_eq!(refus.unwrap_err().code(), Some(CodeRefus::ConflitDeVersion));
    assert!(!b.executer(message, perdant).await.unwrap().doublon);
    assert_eq!(decisions(&b, &x).await[0].voix.len(), 2);
}

// @edge — R-14, R-25 : deux propositions concurrentes du même `decision_id` : une seule décision ;
// l'autre reçoit `conflit_de_version`, et encore si elle est renvoyée.
#[tokio::test]
async fn r25_deux_propositions_concurrentes_du_meme_identifiant() {
    let b = Banc::new();
    let x = b.constituee().await;
    let (p1, p2) = (b.titulaire(1).await, b.titulaire(2).await);
    let c1 = x.proposer(&x.assemblee, &x.membre(1), &reference());
    let mut c2 = x.proposer(&x.assemblee, &x.membre(2), &reference());
    c2["charge"]["decision_id"] = c1["charge"]["decision_id"].clone();
    let (r1, r2) = tokio::join!(b.executer(&c1, &p1), b.executer(&c2, &p2));
    assert!(r1.is_ok() != r2.is_ok(), "{r1:?} {r2:?}");
    let (refus, message, perdant) = if r1.is_ok() {
        (r2, &c2, &p2)
    } else {
        (r1, &c1, &p1)
    };
    let code = CodeRefus::ConflitDeVersion;
    assert_eq!(refus.unwrap_err().code(), Some(code));
    b.refusee(message, perdant, code, "renvoyée").await;
    assert_eq!(decisions(&b, &x).await.len(), 1);
}

// @negative — R-13 à R-15, R-17 à R-19 : une proposition inexécutable, ou qui cite un inconnu, est
// refusée à la proposition sous le code de la table des refus. La même, sans sa faute, passe.
#[tokio::test]
async fn proposition_inexecutable_refusee_a_la_proposition() {
    use CodeRefus as C;
    let b = Banc::new();
    let x = b.constituee().await;
    let p1 = b.titulaire(1).await;
    let prise = decision_a_l_assemblee(&b, &x).await;
    let inconnu = || json!(id().to_string());
    let admettre = |n, q: &Value| json!({ "type": "admettre_membre", "personne": personne(n), "qualite_id": q });
    let ouvrir = |o: &Value, n, m: &Value| json!({ "type": "ouvrir_mandat", "organe_id": o, "personne": personne(n), "mandat_id": m });
    let adm = &x.administration;
    for (cas, objet, code) in [
        (
            "R-14 qualité prise",
            admettre(9, &x.qualite(1)),
            C::ConflitDeVersion,
        ),
        (
            "R-14 mandat pris",
            ouvrir(adm, 3, &x.mandat(1)),
            C::ConflitDeVersion,
        ),
        (
            "R-15 retirer",
            json!({ "type": "retirer_membre", "qualite_id": inconnu() }),
            C::ObjetInconnu,
        ),
        (
            "R-15 clore",
            json!({ "type": "clore_mandat", "mandat_id": inconnu() }),
            C::ObjetInconnu,
        ),
        (
            "R-15 ouvrir",
            ouvrir(&inconnu(), 3, &inconnu()),
            C::ObjetInconnu,
        ),
        (
            "R-15 durcir",
            json!({ "type": "durcir_plafond", "organe_id": inconnu(), "plafond": 2 }),
            C::ObjetInconnu,
        ),
        ("R-17", admettre(2, &inconnu()), C::TitreDejaOuvert),
        ("R-18", ouvrir(adm, 2, &inconnu()), C::TitreDejaOuvert),
        (
            "R-19",
            ouvrir(&x.assemblee, 3, &inconnu()),
            C::OrganeInadmis,
        ),
    ] {
        let c = x.proposer(&x.assemblee, &x.membre(1), &objet);
        b.refusee(&c, &p1, code, cas).await;
    }
    for (cas, champ, valeur, code) in [
        ("R-13 organe", "organe_id", inconnu(), C::ObjetInconnu),
        ("R-13 corrige", "corrige", inconnu(), C::ObjetInconnu),
        ("R-14 décision", "decision_id", prise, C::ConflitDeVersion),
    ] {
        let mut c = x.proposer(&x.assemblee, &x.membre(1), &reference());
        c["charge"][champ] = valeur;
        b.refusee(&c, &p1, code, cas).await;
    }
    for objet in [
        admettre(9, &inconnu()),
        ouvrir(adm, 3, &inconnu()),
        reference(),
    ] {
        let c = x.proposer(&x.assemblee, &x.membre(1), &objet);
        b.executer(&c, &p1).await.unwrap();
    }
}

// @negative — R-8, R-13 : proposer ou voter sur une entité inconnue, voter sur une décision inconnue.
#[tokio::test]
async fn entite_ou_decision_inconnue_refusee() {
    let b = Banc::new();
    let x = b.constituee().await;
    let p1 = b.titulaire(1).await;
    let d = decision_a_l_assemblee(&b, &x).await;
    for (mut c, cas) in les_deux(&x, &d) {
        c["charge"]["entite_id"] = json!(id().to_string());
        b.refusee(&c, &p1, CodeRefus::ObjetInconnu, cas).await;
    }
    let c = x.voter(&json!(id().to_string()), &x.membre(1), "pour");
    b.refusee(&c, &p1, CodeRefus::ObjetInconnu, "R-13").await;
}

// @security — SEC-015, R-10, QP3 : proposer ou voter sans titre, sous le titre d'autrui ou sous son
// propre titre d'un autre organe. L'acteur est celui du jeton ; 2 a voix dans les deux organes.
#[tokio::test]
async fn sec_015_sans_titre_valable_ni_proposition_ni_voix() {
    let b = Banc::new();
    let x = b.constituee().await;
    let (p2, p9) = (b.titulaire(2).await, b.titulaire(9).await);
    let a_l_ag = decision_a_l_assemblee(&b, &x).await;
    let a_l_adm = decision_a_l_administration(&b, &x).await;
    let invente = json!({ "type": "qualite_de_membre", "id": id().to_string() });
    let (ag, adm) = ((&x.assemblee, &a_l_ag), (&x.administration, &a_l_adm));
    for (cas, qui, (organe, d), titre) in [
        ("titre inventé", &p9, ag, invente),
        ("9 sous la qualité de 1", &p9, ag, x.membre(1)),
        ("2 sous la qualité de 1", &p2, ag, x.membre(1)),
        ("2 sous le mandat de 1", &p2, adm, x.administrateur(1)),
        ("qualité à l'administration", &p2, adm, x.membre(2)),
        ("mandat à l'assemblée", &p2, ag, x.administrateur(2)),
    ] {
        for c in [
            x.proposer(organe, &titre, &reference()),
            x.voter(d, &titre, "pour"),
        ] {
            b.refusee(&c, qui, CodeRefus::SansTitre, cas).await;
        }
    }
    for ((organe, d), titre) in [(ag, x.membre(2)), (adm, x.administrateur(2))] {
        for c in [
            x.proposer(organe, &titre, &reference()),
            x.voter(d, &titre, "pour"),
        ] {
            b.executer(&c, &p2).await.unwrap();
        }
    }
}

// @security — SEC-016, R-21, QP5 : la première voix est définitive. Une valeur différente, sous un
// message neuf (l'idempotence n'y est donc pour rien), est refusée ; la première se relit.
#[tokio::test]
async fn sec_016_seconde_voix_differente_refusee() {
    let b = Banc::new();
    let x = b.constituee().await;
    let p2 = b.titulaire(2).await;
    let d = decision_a_l_assemblee(&b, &x).await;
    b.executer(&x.voter(&d, &x.membre(2), "contre"), &p2)
        .await
        .unwrap();
    for autre in ["pour", "abstention"] {
        let c = x.voter(&d, &x.membre(2), autre);
        b.refusee(&c, &p2, CodeRefus::VoixDejaExprimee, autre).await;
    }
    let lues = decisions(&b, &x).await;
    assert_eq!(lues[0].voix.len(), 1);
    assert_eq!(lues[0].voix[0].valeur, ValeurVoix::Contre);
}

// @security — SEC-014, NFR-E01, R-4 : un agent ou un service, porteur des portées et sous l'identifiant
// même d'un membre, ne propose ni ne vote.
#[tokio::test]
async fn sec_014_agent_et_service_refuses() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = decision_a_l_assemblee(&b, &x).await;
    for nature in [Agent, Service] {
        let machine = b
            .emetteur(1, nature, &[PORTEE_PROPOSER, PORTEE_VOTER])
            .await;
        for (c, cas) in les_deux(&x, &d) {
            b.refusee(&c, &machine, CodeRefus::ActeurNonHumain, cas)
                .await;
        }
    }
}

// @security — SEC-014, R-2, C-4 : chaque acte exige sa portée et elle seule. `entite:proposer` ne vote
// pas, `entite:voter` ne propose pas, aucune autre ne sert ; chacune suffit à son acte.
#[tokio::test]
async fn sec_014_chaque_acte_exige_sa_propre_portee() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = decision_a_l_assemblee(&b, &x).await;
    let [(proposer, _), (voter, _)] = les_deux(&x, &d);
    let autres = [CONSTITUER, "entite:constater", "entite:enregistrer"];
    for (c, sienne, celle_de_l_autre) in [
        (&proposer, PORTEE_PROPOSER, PORTEE_VOTER),
        (&voter, PORTEE_VOTER, PORTEE_PROPOSER),
    ] {
        for portees in [&[][..], &[celle_de_l_autre], &autres] {
            let qui = b.emetteur(1, Personne, portees).await;
            let cas = format!("{portees:?} au lieu de {sienne}");
            b.refusee(c, &qui, CodeRefus::HorsPortee, &cas).await;
        }
        let qui = b.emetteur(1, Personne, &[sienne]).await;
        b.executer(c, &qui).await.unwrap();
    }
}

// @security — SEC-014, SEC-001 : les droits d'abord. Sans la portée, une commande que le domaine
// refuserait aussi rend `hors_portee` : ni l'entité, ni la décision, ni les titres, ni une voix déjà
// exprimée ne se devinent.
#[tokio::test]
async fn sec_014_sans_portee_le_refus_ne_dit_rien() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = decision_a_l_assemblee(&b, &x).await;
    b.executer(&x.voter(&d, &x.membre(1), "pour"), &b.titulaire(1).await)
        .await
        .unwrap();
    let mut ailleurs = x.proposer(&x.assemblee, &x.membre(1), &reference());
    ailleurs["charge"]["entite_id"] = json!(id().to_string());
    let inconnue = json!(id().to_string());
    let sans = b.emetteur(1, Personne, &[CONSTITUER]).await;
    for (c, cas) in [
        (ailleurs, "entité inconnue"),
        (
            x.proposer(&x.assemblee, &x.administrateur(1), &reference()),
            "titre d'un autre organe",
        ),
        (
            x.voter(&inconnue, &x.membre(1), "pour"),
            "décision inconnue",
        ),
        (x.voter(&d, &x.membre(2), "pour"), "titre d'autrui"),
        (x.voter(&d, &x.membre(1), "contre"), "voix déjà exprimée"),
    ] {
        b.refusee(&c, &sans, CodeRefus::HorsPortee, cas).await;
    }
}

// @security — SEC-001, NFR-E02, R-1 : jeton expiré ou session révoquée, sur les deux actes.
#[tokio::test]
async fn nfr_e02_jeton_expire_ou_revoque_refuse() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = decision_a_l_assemblee(&b, &x).await;
    let portees = &[PORTEE_PROPOSER, PORTEE_VOTER];
    let expire = b
        .emetteur_retouche(1, Personne, portees, |h| h.expire_le = maintenant())
        .await;
    let revoque = b
        .emetteur_retouche(1, Personne, portees, |h| {
            h.session = Some(SessionId::try_from("sid-fictif-ferme").unwrap());
        })
        .await;
    let borne = OccurredAt(maintenant().0 + Duration::seconds(1));
    let sid = SessionId::try_from("sid-fictif-ferme").unwrap();
    b.revocations
        .revoquer(Deconnexion::new(None, Some(sid), borne).unwrap())
        .await
        .unwrap();
    for (c, cas) in les_deux(&x, &d) {
        b.refusee(&c, &expire, CodeRefus::JetonExpire, cas).await;
        b.refusee(&c, &revoque, CodeRefus::JetonRevoque, cas).await;
        b.executer(&c, &b.titulaire(1).await).await.unwrap();
    }
}

// @security — SEC-017, R-3, FR-E20 : le plafond relu de l'agrégat vaut pour les deux actes. Sous un
// niveau requis de 2, un jeton de niveau 2 ne suffit pas dans une entité au plafond 1 ; il suffit au
// plafond 2.
#[tokio::test]
async fn sec_017_plafond_de_l_entite_applique_aux_deux_actes() {
    let b = Banc::new();
    let strict = b.service_exigeant(2);
    let p1 = b.titulaire(1).await;
    let (basse, haute) = (
        b.constituee_au_plafond(1).await,
        b.constituee_au_plafond(2).await,
    );
    let d = decision_a_l_assemblee(&b, &basse).await;
    for (c, cas) in les_deux(&basse, &d) {
        b.refusee_par(&strict, &c, &p1, CodeRefus::NiveauInsuffisant, cas)
            .await;
    }
    let d = decision_a_l_assemblee(&b, &haute).await;
    for (c, _) in les_deux(&haute, &d) {
        b.executer_par(&strict, &c, &p1).await.unwrap();
    }
    let faible = b
        .emetteur_retouche(1, Personne, &[PORTEE_PROPOSER, PORTEE_VOTER], |h| {
            h.niveau = Niveau(1);
        })
        .await;
    for (c, cas) in les_deux(&haute, &d) {
        b.refusee_par(&strict, &c, &faible, CodeRefus::NiveauInsuffisant, cas)
            .await;
    }
}

// @security — SEC-021, R-5 : la charge d'un des deux actes, recevable pour son propre type, est refusée
// sous l'autre.
#[tokio::test]
async fn sec_021_charge_de_l_autre_acte_refusee() {
    let b = Banc::new();
    let x = b.constituee().await;
    let p1 = b.titulaire(1).await;
    let d = decision_a_l_assemblee(&b, &x).await;
    for (c, cas) in les_deux(&x, &d) {
        let autre = if cas == VOTER {
            PROPOSER_DECISION
        } else {
            VOTER
        };
        let croisee = commande(autre, &c["charge"]);
        b.refusee(&croisee, &p1, CodeRefus::SchemaInvalide, cas)
            .await;
        b.executer(&c, &p1).await.unwrap();
    }
}

// @security — SEC-021 : au repli aussi. Un fait signé et chaîné dont la charge est celle de l'autre type
// rend la chaîne illisible : une panne, sans code.
#[tokio::test]
async fn sec_021_fait_dont_la_charge_est_de_l_autre_acte_illisible() {
    let b = Banc::new();
    for rang in [0, 1] {
        let x = b.constituee().await;
        let d = decision_a_l_assemblee(&b, &x).await;
        assert_eq!(decisions(&b, &x).await.len(), 1);
        let (c, _) = &les_deux(&x, &d)[rang];
        let croise = [
            TypeMessage::EntiteVoixExprimee,
            TypeMessage::EntiteDecisionProposee,
        ][rang];
        b.pousser(x.entite, croise, c["charge"].clone(), 1).await;
        assert_eq!(
            b.service.entite(x.entite).await,
            Err(ErreurCommande::ChaineIllisible)
        );
    }
}

// @security — SEC-019, I-16 : aucune charge ne porte de date, d'acteur ni de texte libre. Verte dès le
// rouge : le contrat 0.5.0 (E0.2) ferme déjà ces charges.
#[tokio::test]
async fn sec_019_ni_date_ni_acteur_ni_texte_libre_dans_la_charge() {
    let titre = json!({ "type": "mandat", "id": id().to_string() });
    let e = id().to_string();
    let charges = [
        (
            PROPOSER_DECISION,
            json!({ "entite_id": e, "decision_id": e, "organe_id": e, "titre": titre,
                    "objet": reference() }),
        ),
        (
            VOTER,
            json!({ "entite_id": e, "decision_id": e, "titre": titre, "voix": "pour" }),
        ),
    ];
    let lue = |t, c: &Value| serde_json::from_value::<contrat::Commande>(commande(t, c));
    for (t, charge) in charges {
        assert!(lue(t, &charge).is_ok());
        for champ in ["survenu_le", "acteur", "commentaire"] {
            for chemin in ["", "/titre", "/objet"] {
                let mut fautive = charge.clone();
                if let Some(cible) = fautive.pointer_mut(chemin) {
                    cible[champ] = json!("x");
                    assert!(lue(t, &fautive).is_err(), "{t}{chemin} {champ}");
                }
            }
        }
    }
}

// @security — NFR-E03, SEC-004, R-26 : signataire coupé, rien n'est écrit ; rétabli, le même message
// passe.
#[tokio::test]
async fn r26_signataire_indisponible_rien_d_ecrit() {
    let b = Banc::new();
    let x = b.constituee().await;
    let p1 = b.titulaire(1).await;
    let d = decision_a_l_assemblee(&b, &x).await;
    for (c, cas) in les_deux(&x, &d) {
        b.signataire.coupe.store(true, Ordering::SeqCst);
        b.refusee(&c, &p1, CodeRefus::SignataireIndisponible, cas)
            .await;
        b.signataire.coupe.store(false, Ordering::SeqCst);
        assert!(!b.executer(&c, &p1).await.unwrap().doublon);
    }
}

// @edge — table des refus : les trois refus nouveaux du domaine ont leur code du contrat.
#[test]
fn chaque_refus_nouveau_a_son_code() {
    use entite_domain::ErreurDomaine as D;
    for (e, code) in [
        (D::VoixDejaExprimee, CodeRefus::VoixDejaExprimee),
        (D::TitreDejaOuvert, CodeRefus::TitreDejaOuvert),
        (D::OrganeInadmis, CodeRefus::OrganeInadmis),
    ] {
        assert_eq!(ErreurCommande::Domaine(e).code(), Some(code), "{e:?}");
    }
}

// @security — SEC-016, I-10, R-21, R-25 : « pour » et « contre » en concurrence sous le même titre, dans
// les deux ordres d'envoi. Une seule passe ; l'autre reçoit `conflit_de_version`, puis
// `voix_deja_exprimee` au renvoi, jamais un doublon, qui ferait croire sa voix comptée. La voix gardée
// est celle de l'envoi accepté.
#[tokio::test]
async fn sec_016_deux_valeurs_concurrentes_sous_un_titre() {
    for [une, autre] in [["pour", "contre"], ["contre", "pour"]] {
        let b = Banc::new();
        let x = b.constituee().await;
        let p2 = b.titulaire(2).await;
        let d = decision_a_l_assemblee(&b, &x).await;
        let (c1, c2) = (
            x.voter(&d, &x.membre(2), une),
            x.voter(&d, &x.membre(2), autre),
        );
        let avant = b.magasin.ecritures();
        let (r1, r2) = tokio::join!(b.executer(&c1, &p2), b.executer(&c2, &p2));
        assert!(r1.is_ok() != r2.is_ok(), "{r1:?} {r2:?}");
        assert_eq!(b.magasin.ecritures(), (avant.0 + 1, avant.1 + 1));
        let (accepte, refus, perdant, gardee) = if r1.is_ok() {
            (r1, r2, &c2, une)
        } else {
            (r2, r1, &c1, autre)
        };
        assert!(!accepte.unwrap().doublon);
        assert_eq!(refus.unwrap_err().code(), Some(CodeRefus::ConflitDeVersion));
        b.refusee(perdant, &p2, CodeRefus::VoixDejaExprimee, "renvoyée")
            .await;
        let attendue = if gardee == "pour" {
            ValeurVoix::Pour
        } else {
            ValeurVoix::Contre
        };
        let lues: Vec<_> = decisions(&b, &x).await[0]
            .voix
            .iter()
            .map(|v| v.valeur)
            .collect();
        assert_eq!(lues, [attendue]);
    }
}

// @happy — FR-E11 : les trois valeurs d'une voix, abstention comprise, se relisent de la chaîne telles
// qu'elles ont été exprimées, chacune sous le titre de qui l'a exprimée.
#[tokio::test]
async fn les_trois_valeurs_de_voix_relues_de_la_chaine() {
    let b = Banc::new();
    let x = b.constituee().await;
    let d = decision_a_l_assemblee(&b, &x).await;
    let cas = [
        ("pour", ValeurVoix::Pour),
        ("contre", ValeurVoix::Contre),
        ("abstention", ValeurVoix::Abstention),
    ];
    for (n, (voix, _)) in (1..).zip(&cas) {
        let c = x.voter(&d, &x.membre(n), voix);
        let qui = b.titulaire(u32::try_from(n).unwrap()).await;
        b.executer(&c, &qui).await.unwrap();
    }
    let lues: Vec<_> = decisions(&b, &x).await[0]
        .voix
        .iter()
        .map(|v| (v.titre, v.valeur))
        .collect();
    let attendues: Vec<_> = (1..)
        .zip(&cas)
        .map(|(n, (_, valeur))| {
            let titre = Titre::QualiteDeMembre(QualiteId::from_uuid(uuid(&x.qualite(n))));
            (titre, *valeur)
        })
        .collect();
    assert_eq!(lues, attendues);
}

// @edge — NFR-E04 : le même message, renvoyé tel quel par la même personne une fois traité, rend
// l'accusé d'origine marqué doublon et n'écrit rien. Une proposition n'y est pas prise pour un
// `decision_id` déjà utilisé.
#[tokio::test]
async fn nfr_e04_rejeu_successif_rend_l_accuse_d_origine() {
    let b = Banc::new();
    let x = b.constituee().await;
    let p1 = b.titulaire(1).await;
    let d = decision_a_l_assemblee(&b, &x).await;
    for (c, cas) in les_deux(&x, &d) {
        let origine = b.executer(&c, &p1).await.unwrap();
        assert!(!origine.doublon, "{cas}");
        let avant = b.magasin.ecritures();
        for _ in 0..2 {
            let attendu = contrat::Accuse {
                doublon: true,
                ..origine.clone()
            };
            assert_eq!(b.executer(&c, &p1).await, Ok(attendu), "{cas}");
        }
        assert_eq!(b.magasin.ecritures(), avant, "{cas} : une écriture");
    }
}

// @negative — I-2 : une décision ou une voix signée et chaînée au flux d'une entité, mais dont la charge
// en nomme une autre, rend la chaîne illisible : une panne, sans code. La même charge, au nom de
// l'entité du flux, se relit.
#[tokio::test]
async fn i2_decision_ou_voix_d_une_autre_entite_rend_le_flux_illisible() {
    let b = Banc::new();
    let p1 = b.titulaire(1).await;
    for rang in [0, 1] {
        for etranger in [false, true] {
            let x = b.constituee().await;
            let d = decision_a_l_assemblee(&b, &x).await;
            let commandes = les_deux(&x, &d);
            let (c, cas) = &commandes[rang];
            let fait = [
                TypeMessage::EntiteDecisionProposee,
                TypeMessage::EntiteVoixExprimee,
            ][rang];
            let mut charge = c["charge"].clone();
            if etranger {
                charge["entite_id"] = json!(id().to_string());
            }
            b.pousser(x.entite, fait, charge, 1).await;
            let lue = b.service.entite(x.entite).await;
            if !etranger {
                assert!(lue.is_ok(), "{cas} : {lue:?}");
                continue;
            }
            assert_eq!(lue, Err(ErreurCommande::ChaineIllisible), "{cas}");
            let avant = b.magasin.ecritures();
            let suite = x.voter(&d, &x.membre(1), "pour");
            assert_eq!(
                b.executer(&suite, &p1).await,
                Err(ErreurCommande::ChaineIllisible),
                "{cas}"
            );
            assert_eq!(b.magasin.ecritures(), avant, "{cas} : une écriture");
        }
    }
}

// @security — SEC-014, SEC-001 : les droits se jugent avant la lecture du flux. Quand il est illisible,
// un jeton sans la portée de l'acte reçoit `hors_portee`, jamais la panne ; seul le porteur habilité la
// voit.
#[tokio::test]
async fn sec_014_sans_portee_un_flux_illisible_ne_se_voit_pas() {
    let b = Banc::new();
    let x = b.constituee().await;
    let p1 = b.titulaire(1).await;
    let d = decision_a_l_assemblee(&b, &x).await;
    let sans_portee = b.emetteur(1, Personne, &[]).await;
    b.magasin.illisible.store(true, Ordering::SeqCst);
    for (c, cas) in les_deux(&x, &d) {
        b.refusee(&c, &sans_portee, CodeRefus::HorsPortee, cas)
            .await;
        assert_eq!(
            b.executer(&c, &p1).await,
            Err(ErreurCommande::ChaineIllisible),
            "{cas}"
        );
    }
}

// @negative — R-14, décision du PO du 2026-12-28 : une proposition dont la décision et la qualité ou le
// mandat à créer portent le même identifiant est refusée au dépôt, rien n'est écrit : adoptée, elle ne
// pourrait pas s'exécuter. Le code est `schema_invalide`, comme en R-7 (PO, 2026-12-29). La même, sous des
// identifiants distincts, passe.
#[tokio::test]
async fn proposition_dont_deux_identifiants_sont_egaux_refusee() {
    let b = Banc::new();
    let x = b.constituee().await;
    let p1 = b.titulaire(1).await;
    for (champ, objet) in [
        (
            "qualite_id",
            json!({ "type": "admettre_membre", "personne": personne(9),
                    "qualite_id": id().to_string() }),
        ),
        (
            "mandat_id",
            json!({ "type": "ouvrir_mandat", "organe_id": x.administration,
                    "personne": personne(3), "mandat_id": id().to_string() }),
        ),
    ] {
        let distincte = x.proposer(&x.assemblee, &x.membre(1), &objet);
        let mut egale = distincte.clone();
        egale["charge"]["decision_id"] = objet[champ].clone();
        b.refusee(&egale, &p1, CodeRefus::SchemaInvalide, champ)
            .await;
        let mut distincte = distincte;
        distincte["message_id"] = json!(id().to_string());
        b.executer(&distincte, &p1).await.unwrap();
    }
}

// @security — SEC-015, R-10, décision du PO du 2026-12-29 : dans une entité constituée, qui n'y tient aucun
// titre reçoit `sans_titre`, que l'organe ou la décision visés existent ou non : le refus ne dit pas s'ils
// existent. La règle vaut sous un titre inventé comme sous celui d'autrui.
#[tokio::test]
async fn sec_015_sans_titre_n_apprend_pas_si_l_objet_existe() {
    let b = Banc::new();
    let x = b.constituee().await;
    let p9 = b.titulaire(9).await;
    let d = decision_a_l_assemblee(&b, &x).await;
    let inconnu = || json!(id().to_string());
    let invente = json!({ "type": "qualite_de_membre", "id": inconnu() });
    for titre in [x.membre(1), x.administrateur(1), invente] {
        for (existe, organe, decision) in [
            ("connu", x.assemblee.clone(), d.clone()),
            ("inconnu", inconnu(), inconnu()),
        ] {
            for (acte, c) in [
                ("proposer", x.proposer(&organe, &titre, &reference())),
                ("voter", x.voter(&decision, &titre, "pour")),
            ] {
                let cas = format!("{acte}, objet {existe}, sous {titre}");
                b.refusee(&c, &p9, CodeRefus::SansTitre, &cas).await;
            }
        }
    }
}

// @security — SEC-015, R-10, décision du PO du 2026-12-29 : un titulaire qui cite le titre d'autrui reçoit
// `sans_titre`, que l'organe ou la décision visés existent ou non. Sous le sien, il apprend qu'ils sont inconnus.
#[tokio::test]
async fn sec_015_titre_d_autrui_sur_un_objet_inconnu_sans_titre() {
    let b = Banc::new();
    let x = b.constituee().await;
    let p1 = b.titulaire(1).await;
    decision_a_l_assemblee(&b, &x).await;
    let inconnu = || json!(id().to_string());
    for (titre, code) in [
        (x.membre(2), CodeRefus::SansTitre),
        (x.administrateur(2), CodeRefus::SansTitre),
        (x.membre(1), CodeRefus::ObjetInconnu),
    ] {
        for (acte, c) in [
            ("proposer", x.proposer(&inconnu(), &titre, &reference())),
            ("voter", x.voter(&inconnu(), &titre, "pour")),
        ] {
            b.refusee(&c, &p1, code, &format!("{acte} sous {titre}"))
                .await;
        }
    }
}

// @negative — R-14, R-7, décisions du PO du 2026-12-29 : l'identifiant de l'entité ne se redonne ni à la
// décision, ni à la qualité ou au mandat qu'elle veut créer ; `schema_invalide`, comme à la constitution, où
// l'organe est jugé aussi (une proposition n'en crée pas). Cas voisin permis : l'identifiant d'une **autre**
// entité, que celle-ci ne connaît pas.
#[tokio::test]
async fn proposition_qui_reprend_l_identifiant_de_l_entite_refusee() {
    let b = Banc::new();
    let x = b.constituee().await;
    let p1 = b.titulaire(1).await;
    let admettre = json!({ "type": "admettre_membre", "personne": personne(9),
                           "qualite_id": id().to_string() });
    let ouvrir = json!({ "type": "ouvrir_mandat", "organe_id": x.administration,
                         "personne": personne(3), "mandat_id": id().to_string() });
    for (chemin, objet) in [
        ("/charge/decision_id", reference()),
        ("/charge/decision_id", admettre.clone()),
        ("/charge/decision_id", ouvrir.clone()),
        ("/charge/objet/qualite_id", admettre),
        ("/charge/objet/mandat_id", ouvrir),
    ] {
        let voisine = b.constituee().await;
        let mut c = x.proposer(&x.assemblee, &x.membre(1), &objet);
        *c.pointer_mut(chemin).unwrap() = json!(x.entite.to_string());
        b.refusee(&c, &p1, CodeRefus::SchemaInvalide, chemin).await;
        *c.pointer_mut(chemin).unwrap() = json!(voisine.entite.to_string());
        b.executer(&c, &p1).await.unwrap();
    }
}

/// `proposition` sous chaque égalité interdite entre ses identifiants et celui de l'entité, chacune sous un
/// message neuf : la charge entière est cohérente à cette égalité près.
fn identifiants_confondus(proposition: &Value, administration: &Value) -> Vec<(String, Value)> {
    let admettre = json!({ "type": "admettre_membre", "personne": personne(9),
                           "qualite_id": id().to_string() });
    let ouvrir = json!({ "type": "ouvrir_mandat", "organe_id": administration,
                         "personne": personne(3), "mandat_id": id().to_string() });
    [
        ("/decision_id", "entite_id", reference()),
        ("/objet/qualite_id", "entite_id", admettre.clone()),
        ("/objet/qualite_id", "decision_id", admettre),
        ("/objet/mandat_id", "entite_id", ouvrir.clone()),
        ("/objet/mandat_id", "decision_id", ouvrir),
    ]
    .into_iter()
    .map(|(chemin, egal_a, objet)| {
        let mut charge = proposition["charge"].clone();
        charge["objet"] = objet;
        let valeur = charge[egal_a].clone();
        *charge.pointer_mut(chemin).unwrap() = valeur;
        let cas = format!("{chemin} = {egal_a}");
        (cas, commande(PROPOSER_DECISION, &charge))
    })
    .collect()
}

// @security — SEC-015, décision du PO du 2026-12-29 (le titre se juge avant tout autre défaut), jusqu'au code du
// contrat : des identifiants confondus sous le titre d'autrui, ou de qui n'est rien, donnent `sans_titre`, pas
// `schema_invalide`. Sous son propre titre, 1 apprend le défaut.
#[tokio::test]
async fn sec_015_identifiants_confondus_sans_titre_d_abord() {
    let b = Banc::new();
    let x = b.constituee().await;
    let (p1, p9) = (b.titulaire(1).await, b.titulaire(9).await);
    let proposition = |titre| x.proposer(&x.assemblee, &titre, &reference());
    for (cas, c) in identifiants_confondus(&proposition(x.membre(2)), &x.administration) {
        b.refusee(&c, &p1, CodeRefus::SansTitre, &cas).await;
        b.refusee(&c, &p9, CodeRefus::SansTitre, &cas).await;
    }
    for (cas, c) in identifiants_confondus(&proposition(x.membre(1)), &x.administration) {
        b.refusee(&c, &p1, CodeRefus::SchemaInvalide, &cas).await;
    }
}

// @negative @security — I-3, R-10, SEC-015, décision du PO du 2026-12-29 : dans une entité dont un fondateur n'a pas consenti,
// proposer et voter reçoivent `sans_titre`, sous la qualité comme sous le mandat annoncés ; rien n'est écrit.
#[tokio::test]
async fn i3_entite_en_constitution_sans_titre() {
    let b = Banc::new();
    let e = id();
    let c = proposer(e, &[1, 2]);
    let (p1, p2) = (b.fondateur(1).await, b.fondateur(2).await);
    b.executer(&c, &p1).await.unwrap();
    b.executer(&consentir(e), &p1).await.unwrap();
    let charge = &c["charge"];
    let mandat = &charge["administrateurs_initiaux"][0]["mandat_id"];
    let t1 = b.titulaire(1).await;
    let actes = || {
        [
            (
                "assemblee_generale",
                json!({ "type": "qualite_de_membre", "id": charge["qualites"][0] }),
            ),
            (
                "organe_administration",
                json!({ "type": "mandat", "id": mandat }),
            ),
        ]
        .map(|(organe, titre)| {
            let organe = &charge["organes"][organe];
            [
                commande(
                    PROPOSER_DECISION,
                    &json!({ "entite_id": e.to_string(), "decision_id": id().to_string(),
                             "organe_id": organe, "titre": titre, "objet": reference() }),
                ),
                commande(
                    VOTER,
                    &json!({ "entite_id": e.to_string(), "decision_id": id().to_string(),
                             "titre": titre, "voix": "pour" }),
                ),
            ]
        })
    };
    for [propose, vote] in actes() {
        // Un second défaut ne change pas la réponse (SEC-015, le titre d'abord).
        for (cas, c) in
            identifiants_confondus(&propose, &charge["organes"]["organe_administration"])
        {
            b.refusee(&c, &t1, CodeRefus::SansTitre, &cas).await;
        }
        b.refusee(&propose, &t1, CodeRefus::SansTitre, "proposer")
            .await;
        b.refusee(&vote, &t1, CodeRefus::SansTitre, "voter").await;
    }
    // Le dernier consentement ouvre les titres : la même proposition passe.
    b.executer(&consentir(e), &p2).await.unwrap();
    for [propose, _] in actes() {
        b.executer(&propose, &t1).await.unwrap();
    }
}
