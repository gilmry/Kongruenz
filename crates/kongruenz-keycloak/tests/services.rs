//! Le vérificateur contre un vrai Keycloak (story 1.8), levé par `harness/run-services.sh`.
//!
//! Ignorés sans `KZ_SERVICES` : `bash harness/run-services.sh` les joue avec `--ignored`. Deux
//! royaumes fictifs (`kz-essai`, `kz-autre`) importés au lancement ; mot de passe de l'utilisateur
//! fictif tiré au lancement (`KZ_KC_MDP`), jamais écrit dans le dépôt.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "tests : un échec doit s'arrêter net"
)]

use std::sync::Arc;

use kongruenz_kernel::enveloppe::NatureActeur;
use kongruenz_kernel::habilitation::{
    ErreurJeton, Habilitations, Niveau, VerificateurJeton, verifier_et_deposer,
};
use kongruenz_kernel::time::SystemClock;
use kongruenz_keycloak::{Configuration, JwksHttp, VerificateurKeycloak};
use kongruenz_memoire::HabilitationsMemoire;

fn env(nom: &str) -> Option<String> {
    std::env::var("KZ_SERVICES").ok()?;
    Some(std::env::var(nom).unwrap_or_else(|_| panic!("{nom} absent")))
}

fn royaume(adresse: &str, nom: &str) -> String {
    format!("{adresse}/realms/{nom}")
}

/// Un jeton d'accès de l'utilisateur fictif, par le flux « mot de passe » du client public.
async fn jeton(adresse: &str, nom: &str, mdp: &str) -> String {
    let corps = format!(
        "grant_type=password&client_id=kz-essai&username=associe-fictif&password={mdp}&scope=openid"
    );
    let reponse = reqwest::Client::new()
        .post(format!(
            "{}/protocol/openid-connect/token",
            royaume(adresse, nom)
        ))
        .header("content-type", "application/x-www-form-urlencoded")
        .body(corps)
        .send()
        .await
        .unwrap();
    assert!(
        reponse.status().is_success(),
        "jeton : {}",
        reponse.status()
    );
    let v: serde_json::Value = serde_json::from_slice(&reponse.bytes().await.unwrap()).unwrap();
    v["access_token"].as_str().unwrap().to_owned()
}

fn verificateur(adresse: &str, certs: &str) -> VerificateurKeycloak {
    VerificateurKeycloak::new(
        Arc::new(JwksHttp::new(certs).unwrap()),
        Arc::new(SystemClock),
        Configuration::new(royaume(adresse, "kz-essai"), "kongruenz"),
    )
}

#[tokio::test]
#[ignore = "vrai Keycloak : bash harness/run-services.sh"]
async fn jeton_keycloak_verifie_et_depose() {
    let (Some(adresse), Some(mdp)) = (env("KZ_KC_ADRESSE"), env("KZ_KC_MDP")) else {
        return;
    };
    let certs = format!(
        "{}/protocol/openid-connect/certs",
        royaume(&adresse, "kz-essai")
    );
    let v = verificateur(&adresse, &certs);
    let brut = jeton(&adresse, "kz-essai", &mdp).await;

    let verifie = v.verifier(&brut).await.unwrap();
    let h = &verifie.habilitation;
    assert_eq!(h.nature_acteur, NatureActeur::Personne);
    assert_eq!(h.role.as_str(), "associe");
    assert!(
        h.portees
            .iter()
            .any(|p| p.as_str() == "associe.rfc.consentir")
    );
    assert!(h.niveau >= Niveau(0));

    let registre = HabilitationsMemoire::default();
    let jti = verifier_et_deposer(&v, &registre, &brut).await.unwrap();
    assert_eq!(jti, verifie.jti);
    assert_eq!(registre.lire(&jti).await.unwrap().as_ref(), Some(h));

    // Signature altérée : un caractère de la signature change.
    let (tete, signature) = brut.rsplit_once('.').unwrap();
    let premier = if signature.starts_with('A') { 'B' } else { 'A' };
    let altere = format!("{tete}.{premier}{}", &signature[1..]);
    assert_eq!(v.verifier(&altere).await, Err(ErreurJeton::Invalide));
}

#[tokio::test]
#[ignore = "vrai Keycloak : bash harness/run-services.sh"]
async fn jeton_d_un_autre_royaume_refuse() {
    let (Some(adresse), Some(mdp)) = (env("KZ_KC_ADRESSE"), env("KZ_KC_MDP")) else {
        return;
    };
    let certs = format!(
        "{}/protocol/openid-connect/certs",
        royaume(&adresse, "kz-essai")
    );
    let v = verificateur(&adresse, &certs);
    // Le royaume kz-autre a ses propres clés : `kid` inconnu, relecture, toujours inconnu.
    let autre = jeton(&adresse, "kz-autre", &mdp).await;
    assert_eq!(v.verifier(&autre).await, Err(ErreurJeton::Invalide));
    // Même si l'on fait confiance aux clés de kz-autre, l'émetteur n'est pas le bon.
    let certs_autre = format!(
        "{}/protocol/openid-connect/certs",
        royaume(&adresse, "kz-autre")
    );
    let confiant = verificateur(&adresse, &certs_autre);
    assert_eq!(confiant.verifier(&autre).await, Err(ErreurJeton::Invalide));
}

#[tokio::test]
#[ignore = "vrai Keycloak : bash harness/run-services.sh"]
async fn jwks_injoignable_indisponible() {
    let (Some(adresse), Some(mdp)) = (env("KZ_KC_ADRESSE"), env("KZ_KC_MDP")) else {
        return;
    };
    let brut = jeton(&adresse, "kz-essai", &mdp).await;
    // Port 9 (discard) fermé en local : la connexion est refusée.
    let v = verificateur(&adresse, "http://127.0.0.1:9/certs");
    assert_eq!(v.verifier(&brut).await, Err(ErreurJeton::Indisponible));
}
