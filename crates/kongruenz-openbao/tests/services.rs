//! Story 1.9 contre un vrai OpenBao (gate `services`, `harness/run-services.sh`).
//!
//! Ignorés par défaut : ils ne tournent qu'avec `--ignored` et `KZ_SERVICES=1`. Le harness lève un
//! serveur de dev éphémère, active `transit`, crée les clés `kz-audit` et `kz-rotation` (ed25519,
//! non exportables), `kz-exportable` et `kz-aes`, et un jeton applicatif sous la politique
//! `kz-signer` (signer et lire, rien d'autre). Le jeton racine ne sert qu'aux gestes
//! d'administration du test (rotation, tentative d'export).

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    reason = "cible de test : un échec de connexion ou d'assertion est l'échec voulu du gate"
)]

use std::num::NonZeroU64;
use std::sync::Arc;

use chrono::Utc;
use kongruenz_kernel::audit::{
    CleId, EntreeAudit, ErreurSignataire, Signataire, Verdict, sceller, verifier_chaine,
};
use kongruenz_kernel::cles::{ErreurRegistre, RegistreCles, trousseau_archive, verifier_flux};
use kongruenz_kernel::enveloppe::{
    ActeurId, Enveloppe, JetonId, MessageId, NatureActeur, NomType, Role, Segment, TraceId,
    TypeMessage, Vocabulaire,
};
use kongruenz_kernel::event_store::{Hash32, StreamId, Version};
use kongruenz_kernel::faits::auditer;
use kongruenz_kernel::time::OccurredAt;
use kongruenz_kernel::vocabulaire::Charge;
use kongruenz_memoire::{MagasinAuditMemoire, RegistreClesMemoire};
use kongruenz_openbao::{ErreurConnexion, JetonAcces, SignataireOpenBao};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Proposee {
    n: u64,
}

impl Charge for Proposee {
    fn convient_a(&self, t: &TypeMessage) -> bool {
        t.nom_qualifie() == "associe.rfc.Proposee"
    }
}

fn env(var: &str) -> String {
    assert!(
        std::env::var_os("KZ_SERVICES").is_some(),
        "KZ_SERVICES absent : jouer par harness/run-services.sh"
    );
    std::env::var(var).unwrap_or_else(|_| panic!("{var} absent"))
}

fn jeton() -> JetonAcces {
    JetonAcces::new(env("KZ_BAO_JETON"))
}

async fn signataire(nom: &str) -> Result<SignataireOpenBao, ErreurConnexion> {
    SignataireOpenBao::connecter(&env("KZ_BAO_ADRESSE"), "transit", nom, "bao", jeton()).await
}

fn enveloppe(agregat: Uuid, v: u64) -> Enveloppe {
    Enveloppe::constructeur()
        .message_id(MessageId::new())
        .type_message(TypeMessage::new(
            Segment::try_from("associe").unwrap(),
            Segment::try_from("rfc").unwrap(),
            NomType::try_from("Proposee").unwrap(),
            NonZeroU64::MIN,
        ))
        .vocabulaire(Vocabulaire::AdconEvenement)
        .survenu_le(OccurredAt(Utc::now()))
        .agregat_id(agregat)
        .agregat_version(Version(v))
        .acteur(ActeurId::try_from("sujet-fictif-1").unwrap())
        .nature_acteur(NatureActeur::Personne)
        .role(Role::try_from("associe").unwrap())
        .jeton_id(JetonId::try_from("jti-fictif-1").unwrap())
        .trace_id(TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736").unwrap())
        .cause(MessageId::new())
        .construire()
        .unwrap()
}

async fn chaine(
    s: &dyn Signataire,
    agregat: Uuid,
    de: u64,
    a: u64,
    mut precedent: Option<EntreeAudit>,
) -> Vec<EntreeAudit> {
    let mut entrees = Vec::new();
    for v in de..=a {
        let e = sceller(
            precedent.as_ref(),
            enveloppe(agregat, v),
            &Proposee { n: v },
            s,
        )
        .await
        .expect("sceller");
        precedent = Some(e.clone());
        entrees.push(e);
    }
    entrees
}

async fn admin(methode: reqwest::Method, chemin: &str) -> reqwest::StatusCode {
    reqwest::Client::new()
        .request(methode, format!("{}/v1/{chemin}", env("KZ_BAO_ADRESSE")))
        .header("X-Vault-Token", env("KZ_BAO_RACINE"))
        .send()
        .await
        .expect("requête d'administration")
        .status()
}

// @happy — signer par OpenBao puis vérifier par la routine commune (`verifier_chaine`).
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn signer_puis_verifier() {
    let s = signataire("kz-audit").await.expect("connexion");
    assert_eq!(s.cle_courante(), CleId::try_from("bao-v1").unwrap());
    let agregat = Uuid::now_v7();
    let entrees = chaine(&s, agregat, 1, 3, None).await;
    assert!(
        entrees
            .iter()
            .all(|e| e.signature.cle_id.as_str() == "bao-v1")
    );
    let t = s.trousseau().await.expect("trousseau");
    assert!(matches!(
        verifier_chaine(&StreamId::new("associe.rfc", agregat), &entrees, &t),
        Verdict::Intacte { entrees: 3, .. }
    ));
    // Une signature retouchée est refusée par la même routine.
    let mut fausse = entrees.clone();
    fausse[1].signature.octets[0] ^= 1;
    assert!(matches!(
        verifier_chaine(&StreamId::new("associe.rfc", agregat), &fausse, &t),
        Verdict::Rompue {
            version: Version(2),
            ..
        }
    ));
}

// @happy — perte d'OpenBao : les clés publiques sont consignées au registre à la connexion ; une
// fois le signataire disparu, la chaîne écrite par OpenBao vérifie sur le magasin et le registre.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn verification_apres_perte_d_openbao() {
    let registre = Arc::new(RegistreClesMemoire::new());
    let magasin = MagasinAuditMemoire::new();
    let agregat = Uuid::now_v7();
    {
        let s = signataire("kz-audit")
            .await
            .expect("connexion")
            .avec_registre(registre.clone())
            .await
            .expect("registre");
        for v in 1..=3 {
            auditer(
                &magasin,
                &s,
                enveloppe(agregat, v),
                &Proposee { n: v },
                MessageId::new(),
                &(),
            )
            .await
            .expect("auditer");
        }
    }
    let cles = registre.toutes().await.expect("registre");
    assert!(cles.iter().any(|(id, _)| id.as_str() == "bao-v1"));
    assert!(matches!(
        verifier_flux(
            &magasin,
            registre.as_ref(),
            &StreamId::new("associe.rfc", agregat)
        )
        .await,
        Ok(Verdict::Intacte { entrees: 3, .. })
    ));
}

// @security — OpenBao recréé (même nom, clé régénérée) : le registre porte déjà une autre clé
// sous `bao-v1`, la connexion est refusée et rien ne signe sous un identifiant usurpé.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn cle_regeneree_refusee() {
    let registre = Arc::new(RegistreClesMemoire::new());
    let ancienne = kongruenz_memoire::SignataireLocal::new("x").expect("signataire");
    let (_, publique) = ancienne
        .trousseau()
        .cles()
        .next()
        .map(|(i, c)| (i.clone(), c))
        .expect("clé");
    registre
        .consigner(&CleId::try_from("bao-v1").unwrap(), publique)
        .await
        .expect("consigner");
    let r = signataire("kz-audit")
        .await
        .expect("connexion")
        .avec_registre(registre)
        .await
        .map(|_| ());
    assert_eq!(r, Err(ErreurConnexion::Registre(ErreurRegistre::Conflit)));
}

// @edge — rotation de version : les nouvelles entrées signent en v2, les anciennes se vérifient
// encore, la chaîne mêlée reste intacte.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn rotation_de_version() {
    let registre = Arc::new(RegistreClesMemoire::new());
    let s = signataire("kz-rotation")
        .await
        .expect("connexion")
        .avec_registre(registre.clone())
        .await
        .expect("registre");
    let agregat = Uuid::now_v7();
    let avant = chaine(&s, agregat, 1, 2, None).await;
    let consignees = registre.toutes().await.expect("registre").len();
    let v_avant = s.cle_courante();
    assert_eq!(
        admin(reqwest::Method::POST, "transit/keys/kz-rotation/rotate").await,
        reqwest::StatusCode::OK
    );
    let apres = chaine(&s, agregat, 3, 4, avant.last().cloned()).await;
    let v_apres = apres[0].signature.cle_id.clone();
    assert_ne!(v_apres, v_avant, "la signature nomme la nouvelle version");
    assert_eq!(s.cle_courante(), v_apres);
    let tout: Vec<_> = avant.into_iter().chain(apres).collect();
    let t = s.trousseau().await.expect("trousseau");
    assert!(matches!(
        verifier_chaine(&StreamId::new("associe.rfc", agregat), &tout, &t),
        Verdict::Intacte { entrees: 4, .. }
    ));
    // La nouvelle version a été consignée avant la première signature qu'elle a produite : le
    // registre seul vérifie la chaîne mêlée.
    assert_eq!(
        registre.toutes().await.expect("registre").len(),
        consignees + 1
    );
    let archive = trousseau_archive(registre.as_ref()).await.expect("archive");
    assert!(matches!(
        verifier_chaine(&StreamId::new("associe.rfc", agregat), &tout, &archive),
        Verdict::Intacte { entrees: 4, .. }
    ));
}

// @security — clé non exportable : l'export est refusé (même au jeton racine) ; le connecteur
// refuse une clé exportable ou d'un autre type ; le jeton applicatif ne signe pas ailleurs.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn cle_non_exportable_et_droits() {
    let refus = admin(reqwest::Method::GET, "transit/export/signing-key/kz-audit").await;
    assert!(refus.is_client_error(), "export refusé : {refus}");
    assert_eq!(
        signataire("kz-exportable").await.map(|_| ()),
        Err(ErreurConnexion::Exportable)
    );
    assert_eq!(
        signataire("kz-aes").await.map(|_| ()),
        Err(ErreurConnexion::PasEd25519)
    );
    assert_eq!(
        signataire("inconnue").await.map(|_| ()),
        Err(ErreurConnexion::Refusee)
    );
    // Le jeton applicatif peut lire kz-exportable mais pas signer avec : la politique tient.
    let r = reqwest::Client::new()
        .post(format!(
            "{}/v1/transit/sign/kz-exportable",
            env("KZ_BAO_ADRESSE")
        ))
        .header("X-Vault-Token", env("KZ_BAO_JETON"))
        .body(serde_json::json!({ "input": "AAAA" }).to_string())
        .send()
        .await
        .expect("requête");
    assert_eq!(r.status(), reqwest::StatusCode::FORBIDDEN);
}

// @security — le jeton n'apparaît ni dans le `Debug` du signataire ni dans une erreur.
#[tokio::test]
#[ignore = "service : KZ_SERVICES (harness/run-services.sh)"]
async fn jeton_absent_des_journaux() {
    let secret = env("KZ_BAO_JETON");
    let s = signataire("kz-audit").await.expect("connexion");
    let trace = format!("{s:?}");
    assert!(!trace.contains(&secret));
    let mauvais = SignataireOpenBao::connecter(
        &env("KZ_BAO_ADRESSE"),
        "transit",
        "kz-audit",
        "bao",
        JetonAcces::new("jeton-fictif-refuse".into()),
    )
    .await
    .expect_err("jeton refusé");
    assert_eq!(mauvais, ErreurConnexion::Refusee);
    let trace = format!("{mauvais:?} {mauvais}");
    assert!(!trace.contains("jeton-fictif-refuse"));
    let e = s.signer(&Hash32([0; 32])).await.map(|_| ());
    assert_eq!(e, Ok::<(), ErreurSignataire>(()));
}
