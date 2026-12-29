//! TE-E09, SEC-011 (décision du PO du 2026-12-28 : avant le vert de E3.1) : un `message_id` déjà traité ne
//! rend l'accusé d'origine qu'à la personne qui l'a envoyé, pour la même commande. Sous un message connu,
//! une autre personne ou une autre commande est refusée : acquittée `doublon`, elle se croirait enregistrée.
//!
//! Le refus est `conflit_de_version` (PO, 2026-12-29), en séquence comme en concurrence, et rien n'est
//! écrit. Un accusé gardé sans origine, ou venu d'ailleurs, n'acquitte rien. Les actes de la constitution, déjà servis, montrent le défaut tel
//! qu'il est ; ceux de la décision attendent aussi le vert de E3.1.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

mod commun;

use std::sync::Arc;

use chrono::Duration;
use commun::{Banc, Constituee, consentir, id, maintenant, proposer, recue_le, reference};
use entite_application::{CommandeRecue, Emetteur, Politique, ServiceEntite};
use entite_domain::{SituationEntite, ValeurVoix};
use kongruenz_contrat as contrat;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::enveloppe::{MessageId, TraceId};
use kongruenz_kernel::faits::{MessageTraite, MessagesTraites};
use kongruenz_kernel::time::{FixedClock, OccurredAt};
use serde_json::{Value, json};
use uuid::Uuid;

/// `commande`, sous le message de `autre`.
fn sous_le_message_de(autre: &Value, mut commande: Value) -> Value {
    commande["message_id"] = autre["message_id"].clone();
    commande
}

/// `commande`, envoyée par `e` sous un message déjà traité, est refusée, et rien n'est écrit.
async fn refusee(b: &Banc, commande: &Value, e: &Emetteur, cas: &str) {
    b.refusee(commande, e, CodeRefus::ConflitDeVersion, cas)
        .await;
}

/// Deux envois sous le même message, en concurrence : un seul est acquitté, sous son propre accusé ; l'autre
/// est refusé `conflit_de_version`. `faits` : entrées écrites en tout ; un seul message est marqué.
async fn un_seul_acquitte(b: &Banc, envois: [(&Value, &Emetteur); 2], faits: usize, cas: &str) {
    let [(c1, e1), (c2, e2)] = envois;
    assert_eq!(c1["message_id"], c2["message_id"], "{cas}");
    let avant = b.magasin.ecritures();
    let (r1, r2) = tokio::join!(b.executer(c1, e1), b.executer(c2, e2));
    assert_eq!(
        b.magasin.ecritures(),
        (avant.0 + faits, avant.1 + 1),
        "{cas}"
    );
    assert!(r1.is_ok() != r2.is_ok(), "{cas} : {r1:?} {r2:?}");
    let (commande, gagne, perdu) = if r1.is_ok() {
        (c1, r1, r2)
    } else {
        (c2, r2, r1)
    };
    let (accuse, refus) = (gagne.unwrap(), perdu.unwrap_err());
    assert_eq!(refus.code(), Some(CodeRefus::ConflitDeVersion), "{cas}");
    assert_eq!(
        json!(accuse.flux_id),
        commande["charge"]["entite_id"],
        "{cas}"
    );
}

/// `commande`, renvoyée par `e` trente secondes plus tard, sous la trace `trace`.
async fn renvoyer(b: &Banc, commande: &Value, e: &Emetteur, trace: &str) -> contrat::Accuse {
    let plus_tard = |t: OccurredAt| OccurredAt(t.0 + Duration::seconds(30));
    let service = ServiceEntite::new(
        b.magasin.clone(),
        b.habilitations.clone(),
        b.revocations.clone(),
        b.signataire.clone(),
        Arc::new(FixedClock::new(plus_tard(maintenant()))),
        Politique::default(),
    )
    .unwrap();
    let recue = CommandeRecue::depuis_contrat(
        serde_json::from_value(commande.clone()).unwrap(),
        e.clone(),
        plus_tard(recue_le()),
        TraceId::try_from(trace).unwrap(),
    )
    .unwrap();
    service.executer(recue).await.unwrap()
}

/// Le message de `commande`.
fn message(commande: &Value) -> MessageId {
    MessageId(Uuid::parse_str(commande["message_id"].as_str().unwrap()).unwrap())
}

/// Garde `resultat` au registre des messages traités, sous le message de `commande`.
async fn garder(b: &Banc, commande: &Value, resultat: Vec<u8>) {
    let message_id = message(commande);
    b.magasin
        .marquer(MessageTraite {
            message_id,
            resultat,
        })
        .await
        .unwrap();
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
    un_seul_acquitte(&b, [(&c1, &p1), (&c2, &p2)], 1, "deux entités").await;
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
    // Le titre changé seul : même personne, même décision, même valeur.
    let titre = x.voter(&d, &x.administrateur(1), "pour");
    refusee(&b, &sous_le_message_de(&c1, titre), &p1, "autre titre").await;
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

// @security — SEC-011, R-25 : une même personne envoie ensemble deux commandes sous le même message, puis
// deux personnes la même commande. La comparaison vaut aussi pour qui perd la course à l'écriture.
#[tokio::test]
async fn sec_011_meme_message_en_concurrence_compare_personne_et_commande() {
    let b = Banc::new();
    let (p1, p2) = (b.fondateur(1).await, b.fondateur(2).await);
    let c1 = proposer(id(), &[1]);
    let c2 = sous_le_message_de(&c1, proposer(id(), &[1]));
    un_seul_acquitte(&b, [(&c1, &p1), (&c2, &p1)], 1, "deux commandes").await;
    let e = id();
    b.executer(&proposer(e, &[1, 2]), &p1).await.unwrap();
    let c = consentir(e);
    un_seul_acquitte(&b, [(&c, &p1), (&c, &p2)], 1, "deux personnes").await;
}

// @security — SEC-011, R-25 : la même course quand l'acte est déjà tenu, donc sans effet : seul le message
// s'écrit. Deux commandes d'une personne, puis la même commande de deux personnes.
#[tokio::test]
async fn sec_011_meme_message_sans_effet_en_concurrence() {
    let b = Banc::new();
    let (p1, p2) = (b.fondateur(1).await, b.fondateur(2).await);
    let (e1, e2) = (id(), id());
    for e in [e1, e2] {
        b.executer(&proposer(e, &[1, 2]), &p1).await.unwrap();
        b.executer(&consentir(e), &p1).await.unwrap();
        b.executer(&consentir(e), &p2).await.unwrap();
    }
    let c1 = consentir(e1);
    let c2 = sous_le_message_de(&c1, consentir(e2));
    un_seul_acquitte(&b, [(&c1, &p1), (&c2, &p1)], 0, "deux commandes").await;
    let c = consentir(e1);
    un_seul_acquitte(&b, [(&c, &p1), (&c, &p2)], 0, "deux personnes").await;
}

// @security — SEC-011, NFR-E04 : un message sans effet garde lui aussi son origine : la même personne reçoit
// l'accusé du fait qui tient l'acte, une autre est refusée.
#[tokio::test]
async fn sec_011_message_sans_effet_rejoue_par_la_meme_personne_seulement() {
    let b = Banc::new();
    let e = id();
    let (p1, p2) = (b.fondateur(1).await, b.fondateur(2).await);
    b.executer(&proposer(e, &[1, 2]), &p1).await.unwrap();
    let origine = b.executer(&consentir(e), &p1).await.unwrap();
    let c = consentir(e);
    for _ in 0..2 {
        let a = b.executer(&c, &p1).await.unwrap();
        assert!(a.doublon);
        assert_eq!(a.fait_id, origine.fait_id);
    }
    refusee(&b, &c, &p2, "consentement de 2").await;
}

// @security — SEC-011 : le registre des messages est commun aux trois OS. Un accusé gardé sans origine (celui
// d'avant le correctif), fût-il du flux visé, n'acquitte rien ; celui d'un autre OS non plus. Le client reçoit
// `conflit_de_version` et relit l'état (PO, 2026-12-29), jamais une panne, même si la ligne ne se lit pas.
#[tokio::test]
async fn sec_011_accuse_sans_origine_n_acquitte_rien() {
    let b = Banc::new();
    let p1 = b.fondateur(1).await;
    let e = id();
    for (flux_type, flux_id, cas) in [
        ("entite.entite", e, "ancien accusé, même flux"),
        ("deploiement.demande", id(), "accusé du déploiement"),
        ("associe.rfc", id(), "accusé de l'associé"),
    ] {
        let c = proposer(e, &[1]);
        let accuse = json!({
            "message_id": c["message_id"], "fait_id": id().to_string(), "flux_type": flux_type,
            "flux_id": flux_id.to_string(), "version": 1, "hash_entree": "ab".repeat(32),
            "doublon": false });
        garder(&b, &c, serde_json::to_vec(&accuse).unwrap()).await;
        refusee(&b, &c, &p1, cas).await;
    }
    for octets in [b"{}".as_slice(), b"", b"\xff illisible"] {
        let c = proposer(e, &[1]);
        garder(&b, &c, octets.to_vec()).await;
        refusee(&b, &c, &p1, "ligne illisible").await;
    }
}

// @security — SEC-011 : ce qui est gardé pour un message d'un autre flux, tel que le service l'a écrit,
// n'acquitte pas une commande sur celui-ci.
#[tokio::test]
async fn sec_011_accuse_d_un_autre_flux_n_acquitte_rien() {
    let b = Banc::new();
    let p1 = b.fondateur(1).await;
    let ailleurs = proposer(id(), &[1]);
    b.executer(&ailleurs, &p1).await.unwrap();
    let garde = b.magasin.deja_traite(message(&ailleurs)).await;
    let c = proposer(id(), &[1]);
    garder(&b, &c, garde.unwrap().unwrap()).await;
    refusee(&b, &c, &p1, "octets d'un autre flux").await;
}

// @edge — SEC-011, NFR-E04 : un renvoi honnête reste un doublon : même personne, même message, même demande,
// mais une autre trace (l'entrée HTTP en crée une par requête, ou le client la donne) et une autre heure.
// Témoin, vert dès le rouge : il rougit si l'on compare la trace ou l'heure.
#[tokio::test]
async fn nfr_e04_renvoi_sous_une_autre_trace_et_a_une_autre_heure_reste_un_doublon() {
    let b = Banc::new();
    let e = id();
    let p1 = b.fondateur(1).await;
    // Le dernier consentement est sans effet : son message garde aussi son origine.
    for (c, cas) in [
        (proposer(e, &[1, 2]), "proposition"),
        (consentir(e), "consentement"),
        (consentir(e), "sans effet"),
    ] {
        let origine = b.executer(&c, &p1).await.unwrap();
        let avant = b.magasin.ecritures();
        let mut tracee = c.clone();
        tracee["trace_id"] = json!("0af7651916cd43dd8448eb211c80319c");
        for envoi in [c, tracee] {
            let rejeu = renvoyer(&b, &envoi, &p1, "1af7651916cd43dd8448eb211c80319d").await;
            assert!(rejeu.doublon, "{cas}");
            assert_eq!(rejeu.fait_id, origine.fait_id, "{cas}");
        }
        assert_eq!(b.magasin.ecritures(), avant, "{cas} : une écriture");
    }
}

// @security — SEC-011 : toute la demande compte (PO, 2026-12-29), y compris la cause que le client lui donne.
#[tokio::test]
async fn sec_011_autre_cause_sous_un_message_connu_refusee() {
    let b = Banc::new();
    let p1 = b.fondateur(1).await;
    let mut c = proposer(id(), &[1]);
    b.executer(&c, &p1).await.unwrap();
    c["cause"] = json!(id().to_string());
    refusee(&b, &c, &p1, "autre cause").await;
}

// @security — SEC-011, SEC-016 : le message d'une voix sans effet garde lui aussi son origine : 2 qui le
// reprend, pour la voix de 1 ou pour la sienne, est refusé ; 1 reçoit l'accusé de sa première voix.
#[tokio::test]
async fn sec_011_message_d_une_voix_sans_effet_repris_par_autrui_refuse() {
    let b = Banc::new();
    let x = b.constituee().await;
    let (p1, p2) = (b.titulaire(1).await, b.titulaire(2).await);
    let d = decision(&b, &x).await;
    let origine = b.executer(&x.voter(&d, &x.membre(1), "pour"), &p1).await;
    let origine = origine.unwrap();
    let c = x.voter(&d, &x.membre(1), "pour");
    assert!(b.executer(&c, &p1).await.unwrap().doublon);
    refusee(&b, &c, &p2, "la voix de 1").await;
    let de_2 = x.voter(&d, &x.membre(2), "pour");
    refusee(&b, &sous_le_message_de(&c, de_2), &p2, "la voix de 2").await;
    let rejeu = b.executer(&c, &p1).await.unwrap();
    assert!(rejeu.doublon);
    assert_eq!(rejeu.fait_id, origine.fait_id);
    assert_eq!(voix(&b, &x).await, [ValeurVoix::Pour]);
}
