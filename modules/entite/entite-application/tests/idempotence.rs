//! TE-E09, SEC-011 (décision du PO du 2026-12-28 : avant le vert de E3.1) : un `message_id` déjà traité ne
//! rend l'accusé d'origine qu'à la personne qui l'a envoyé, pour la même commande. Sous un message connu,
//! une autre personne ou une autre commande est refusée : acquittée `doublon`, elle se croirait enregistrée.
//!
//! Le code du refus n'est pas fixé ici (proposé au registre, `PROJET.md`) : ces tests exigent un refus du
//! contrat, et que rien ne soit écrit. Les actes de la constitution, déjà servis, montrent le défaut tel
//! qu'il est ; ceux de la décision attendent aussi le vert de E3.1.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

mod commun;

use commun::{Banc, Constituee, consentir, id, proposer, reference};
use entite_application::{Emetteur, ErreurCommande};
use entite_domain::{SituationEntite, ValeurVoix};
use kongruenz_contrat as contrat;
use kongruenz_contrat::CodeRefus;
use serde_json::{Value, json};

/// `commande`, sous le message de `autre`.
fn sous_le_message_de(autre: &Value, mut commande: Value) -> Value {
    commande["message_id"] = autre["message_id"].clone();
    commande
}

/// Vrai pour un refus du contrat. `type_inconnu` n'en est pas un ici : l'acte ne serait pas servi.
fn refuse(r: &Result<contrat::Accuse, ErreurCommande>) -> bool {
    r.as_ref()
        .err()
        .and_then(|e| e.code())
        .is_some_and(|c| c != CodeRefus::TypeInconnu)
}

/// `commande`, envoyée par `e` sous un message déjà traité, est refusée, et rien n'est écrit.
async fn refusee(b: &Banc, commande: &Value, e: &Emetteur, cas: &str) {
    let avant = b.magasin.ecritures();
    let r = b.executer(commande, e).await;
    assert!(refuse(&r), "{cas} : {r:?}");
    assert_eq!(b.magasin.ecritures(), avant, "{cas} : une écriture");
}

/// La personne 1 soumet une décision à l'assemblée générale ; rend son identifiant.
async fn decision(b: &Banc, x: &Constituee) -> Value {
    let c = x.proposer(&x.assemblee, &x.membre(1), &reference());
    b.executer(&c, &b.titulaire(1).await).await.unwrap();
    c["charge"]["decision_id"].clone()
}

/// Les voix de la seule décision de l'entité.
async fn voix(b: &Banc, x: &Constituee) -> Vec<ValeurVoix> {
    let entite = b.service.entite(x.entite).await.unwrap().unwrap();
    entite.decisions()[0]
        .voix
        .iter()
        .map(|v| v.valeur)
        .collect()
}

// @security — SEC-011, I-4 : le consentement du fondateur 2, sous le message du fondateur 1, n'est pas
// acquitté. Sous son propre message, il compte : l'entité est constituée.
#[tokio::test]
async fn sec_011_consentement_d_une_autre_personne_sous_un_message_connu_refuse() {
    let b = Banc::new();
    let e = id();
    let (p1, p2) = (b.fondateur(1).await, b.fondateur(2).await);
    b.executer(&proposer(e, &[1, 2]), &p1).await.unwrap();
    let c1 = consentir(e);
    b.executer(&c1, &p1).await.unwrap();
    refusee(&b, &c1, &p2, "consentement de 2 sous le message de 1").await;
    b.executer(&consentir(e), &p2).await.unwrap();
    let entite = b.service.entite(e).await.unwrap().unwrap();
    assert_eq!(entite.situation(), SituationEntite::Constituee);
}

// @security — SEC-011 : la même personne, sous un message déjà traité, envoie une autre commande : une
// autre entité, un autre acte, ou la même entité dans une autre structure.
#[tokio::test]
async fn sec_011_autre_commande_sous_un_message_connu_refusee() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    let c = proposer(e, &[1]);
    b.executer(&c, &p1).await.unwrap();
    for (autre, cas) in [
        (proposer(id(), &[1]), "autre entité"),
        (consentir(e), "autre acte"),
        (proposer(e, &[1, 2]), "autre structure"),
    ] {
        refusee(&b, &sous_le_message_de(&c, autre), &p1, cas).await;
    }
}

// @security — SEC-011 : l'accusé d'autrui (fait, version, empreinte) ne se rend pas à une personne que
// l'entité ne cite pas, même munie de la portée et de la commande exacte.
#[tokio::test]
async fn sec_011_accuse_d_autrui_non_rendu_a_un_tiers() {
    let b = Banc::new();
    let e = id();
    let (p1, p9) = (b.fondateur(1).await, b.fondateur(9).await);
    for (c, cas) in [
        (proposer(e, &[1]), "proposition"),
        (consentir(e), "consentement"),
    ] {
        b.executer(&c, &p1).await.unwrap();
        refusee(&b, &c, &p9, cas).await;
    }
}

// @security — SEC-011, R-25 : la même règle en concurrence. Deux personnes proposent ensemble deux entités
// sous le même message : une seule passe, l'autre est refusée, jamais acquittée.
#[tokio::test]
async fn sec_011_meme_message_de_deux_personnes_en_concurrence() {
    let b = Banc::new();
    let (p1, p2) = (b.fondateur(1).await, b.fondateur(2).await);
    let c1 = proposer(id(), &[1]);
    let c2 = sous_le_message_de(&c1, proposer(id(), &[2]));
    let (r1, r2) = tokio::join!(b.executer(&c1, &p1), b.executer(&c2, &p2));
    assert_eq!(b.magasin.ecritures(), (1, 1));
    assert!(r1.is_ok() != r2.is_ok(), "{r1:?} {r2:?}");
    assert!(refuse(&r1) || refuse(&r2), "{r1:?} {r2:?}");
}

// @edge — SEC-011, NFR-E04 : la même personne, sous un jeton renouvelé, renvoie la même commande : c'est
// un doublon. Non-régression, verte dès le rouge : le correctif ne doit pas comparer le jeton.
#[tokio::test]
async fn sec_011_meme_personne_sous_un_autre_jeton_reste_un_doublon() {
    let b = Banc::new();
    let e = id();
    for c in [proposer(e, &[1]), consentir(e)] {
        let origine = b.executer(&c, &b.fondateur(1).await).await.unwrap();
        let avant = b.magasin.ecritures();
        let rejeu = b.executer(&c, &b.fondateur(1).await).await.unwrap();
        assert!(rejeu.doublon);
        assert_eq!(rejeu.fait_id, origine.fait_id);
        assert_eq!(b.magasin.ecritures(), avant);
    }
}

// @security — SEC-011, SEC-016, FR-E11 : la voix de 2 sous le message de 1, puis une autre valeur de 1 sous
// son propre message : ni l'une ni l'autre n'est acquittée, seule la première voix se relit. Sous un
// message neuf, celle de 2 compte.
#[tokio::test]
async fn sec_011_autre_voix_sous_un_message_connu_refusee() {
    let b = Banc::new();
    let x = b.constituee().await;
    let (p1, p2) = (b.titulaire(1).await, b.titulaire(2).await);
    let d = decision(&b, &x).await;
    let c1 = x.voter(&d, &x.membre(1), "pour");
    b.executer(&c1, &p1).await.unwrap();
    let de_2 = x.voter(&d, &x.membre(2), "contre");
    refusee(&b, &sous_le_message_de(&c1, de_2.clone()), &p2, "autrui").await;
    let changee = x.voter(&d, &x.membre(1), "contre");
    refusee(&b, &sous_le_message_de(&c1, changee), &p1, "autre valeur").await;
    assert_eq!(voix(&b, &x).await, [ValeurVoix::Pour]);
    b.executer(&de_2, &p2).await.unwrap();
    assert_eq!(voix(&b, &x).await, [ValeurVoix::Pour, ValeurVoix::Contre]);
}

// @security — SEC-011, SEC-015 : sans titre nulle part, un message connu ne rend pas l'accusé d'autrui, ni
// pour la voix exacte, ni pour une entité inconnue ; de même pour une proposition.
#[tokio::test]
async fn sec_011_accuse_d_une_voix_non_rendu_a_qui_n_a_aucun_titre() {
    let b = Banc::new();
    let x = b.constituee().await;
    let (p1, p9) = (b.titulaire(1).await, b.titulaire(9).await);
    let d = decision(&b, &x).await;
    for c in [
        x.voter(&d, &x.membre(1), "pour"),
        x.proposer(&x.assemblee, &x.membre(1), &reference()),
    ] {
        b.executer(&c, &p1).await.unwrap();
        refusee(&b, &c, &p9, "commande exacte").await;
        let mut ailleurs = c.clone();
        ailleurs["charge"]["entite_id"] = json!(id().to_string());
        refusee(&b, &ailleurs, &p9, "entité inconnue").await;
    }
}
