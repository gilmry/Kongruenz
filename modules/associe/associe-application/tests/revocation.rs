//! A-14, option A (décision du PO du 2026-12-12) : l'associé revérifie chaque commande par
//! `relire_et_verifier_revocations`. Une session fermée par une déconnexion de Keycloak
//! (story 1.10) fait refuser ses commandes `jeton_revoque`, même avec un jeton encore valide
//! (PRD, FR-006 v0.2 ; SEC-001). Adaptateurs en mémoire, données fictives.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

mod commun;

use associe_application::{ErreurCommande, JournalAudit};
use commun::*;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::enveloppe::{ActeurId, SessionId};
use kongruenz_kernel::habilitation::ErreurHabilitation;
use kongruenz_kernel::revocation::{Deconnexion, Revocations};
use kongruenz_kernel::time::OccurredAt;

fn session(n: u8) -> SessionId {
    SessionId::try_from(format!("sid-fictif-{n}")).unwrap()
}

// @happy @security — déconnexion de la session reçue : la commande suivante, portée par un jeton
// de cette session encore valide, est refusée `jeton_revoque` et rien n'est écrit.
#[tokio::test]
async fn session_fermee_commande_refusee_jeton_revoque() {
    let b = Banc::new();
    let a1 = b.emetteur_de_session(1, 1, 0).await;
    let p = id();
    b.executer(proposer(id(), p), &a1).await.unwrap();
    b.revocations
        .revoquer(Deconnexion::new(None, Some(session(1)), b.maintenant).unwrap())
        .await
        .unwrap();
    let e = b.executer(consentir(id(), p), &a1).await.unwrap_err();
    assert_eq!(
        e,
        ErreurCommande::Habilitation(ErreurHabilitation::Revoquee)
    );
    assert_eq!(e.code(), Some(CodeRefus::JetonRevoque));
    assert_eq!(b.journal.charger(&flux_rfc(p)).await.unwrap().len(), 1);
}

// @negative — une autre session du même sujet, ou un autre associé, ne sont pas visés.
#[tokio::test]
async fn autre_session_non_visee() {
    let b = Banc::new();
    let ferme = b.emetteur_de_session(1, 1, 0).await;
    let autre_session = b.emetteur_de_session(1, 2, 0).await;
    let autre_associe = b.emetteur_de_session(2, 3, 0).await;
    b.revocations
        .revoquer(Deconnexion::new(None, Some(session(1)), b.maintenant).unwrap())
        .await
        .unwrap();
    let p = id();
    assert!(b.executer(proposer(id(), p), &ferme).await.is_err());
    b.executer(proposer(id(), p), &autre_session).await.unwrap();
    b.executer(consentir(id(), p), &autre_associe)
        .await
        .unwrap();
}

// @edge — par sujet seul : un jeton émis avant la déconnexion est refusé, un jeton d'une session
// ouverte ensuite passe.
#[tokio::test]
async fn sujet_seul_jeton_emis_apres_accepte() {
    let b = Banc::new();
    let avant = b.emetteur_de_session(1, 1, -60).await;
    let apres = b.emetteur_de_session(1, 2, 1).await;
    let borne = OccurredAt(b.maintenant.0 - chrono::Duration::seconds(30));
    b.revocations
        .revoquer(
            Deconnexion::new(
                Some(ActeurId::try_from("sujet-fictif-1").unwrap()),
                None,
                borne,
            )
            .unwrap(),
        )
        .await
        .unwrap();
    let p = id();
    assert_eq!(
        b.executer(proposer(id(), p), &avant)
            .await
            .unwrap_err()
            .code(),
        Some(CodeRefus::JetonRevoque)
    );
    b.executer(proposer(id(), p), &apres).await.unwrap();
}

// @negative — le registre des révocations en panne n'est pas un accord : panne technique, rien
// n'est écrit.
#[tokio::test]
async fn revocations_indisponibles_rien_n_est_ecrit() {
    let b = Banc::avec_revocations_en_panne();
    let a1 = b.emetteur_de_session(1, 1, 0).await;
    let p = id();
    let e = b.executer(proposer(id(), p), &a1).await.unwrap_err();
    assert_eq!(
        e,
        ErreurCommande::Habilitation(ErreurHabilitation::Indisponible)
    );
    assert_eq!(e.code(), None);
    assert!(b.journal.charger(&flux_rfc(p)).await.unwrap().is_empty());
}
