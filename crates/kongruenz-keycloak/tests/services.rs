//! Le vérificateur contre un vrai Keycloak (story 1.8), levé par `harness/run-services.sh`, et
//! la déconnexion back-channel reçue de ce Keycloak (story 1.10) sur un port local tiré au
//! lancement (`KZ_KC_HOTE_DECONNEXION`, `KZ_KC_PORT_DECONNEXION`).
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

/// Écoute une seule requête sur `hote:port` (délai 30 s) et rend son en-tête et son corps.
fn ecouter_une_requete(hote: &str, port: u16) -> std::sync::mpsc::Receiver<(String, String)> {
    use std::io::{Read, Write};
    let ecoute = std::net::TcpListener::bind((hote, port)).unwrap();
    ecoute.set_nonblocking(true).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let mut flux = loop {
            match ecoute.accept() {
                Ok((f, _)) => break f,
                Err(_) if std::time::Instant::now() < fin => {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                Err(_) => return,
            }
        };
        flux.set_nonblocking(false).unwrap();
        flux.set_read_timeout(Some(std::time::Duration::from_secs(10)))
            .unwrap();
        let mut lu = Vec::new();
        let mut morceau = [0u8; 4096];
        let (entete, corps) = loop {
            let n = flux.read(&mut morceau).unwrap_or(0);
            lu.extend_from_slice(&morceau[..n]);
            let texte = String::from_utf8_lossy(&lu).into_owned();
            if let Some((entete, corps)) = texte.split_once("\r\n\r\n") {
                let longueur = entete
                    .lines()
                    .find_map(|l| {
                        let (k, v) = l.split_once(':')?;
                        k.eq_ignore_ascii_case("content-length")
                            .then(|| v.trim().parse::<usize>().ok())?
                    })
                    .unwrap_or(0);
                if corps.len() >= longueur || n == 0 {
                    break (entete.to_owned(), corps.to_owned());
                }
            } else if n == 0 {
                return;
            }
        };
        let _ =
            flux.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        let _ = tx.send((entete, corps));
    });
    rx
}

/// Connexion par mot de passe : jeton d'accès et jeton de rafraîchissement.
async fn connexion(adresse: &str, mdp: &str) -> (String, String) {
    let corps = format!(
        "grant_type=password&client_id=kz-essai&username=associe-fictif&password={mdp}&scope=openid"
    );
    let reponse = reqwest::Client::new()
        .post(format!(
            "{}/protocol/openid-connect/token",
            royaume(adresse, "kz-essai")
        ))
        .header("content-type", "application/x-www-form-urlencoded")
        .body(corps)
        .send()
        .await
        .unwrap();
    assert!(
        reponse.status().is_success(),
        "connexion : {}",
        reponse.status()
    );
    let v: serde_json::Value = serde_json::from_slice(&reponse.bytes().await.unwrap()).unwrap();
    (
        v["access_token"].as_str().unwrap().to_owned(),
        v["refresh_token"].as_str().unwrap().to_owned(),
    )
}

// @happy @negative @edge @security — story 1.10 contre un vrai Keycloak : la déconnexion de la
// session poste un `logout_token` à l'URL du client de connexion ; vérifié, il révoque le jeton
// d'accès de cette session. Une fausse déconnexion, un jeton d'accès posté à sa place ou un
// `aud` attendu sur l'audience des jetons d'accès ne révoquent rien ; la session suivante passe.
#[tokio::test]
#[ignore = "vrai Keycloak : bash harness/run-services.sh"]
async fn deconnexion_back_channel_revoque_la_session() {
    use kongruenz_kernel::revocation::{Revocations, recevoir_deconnexion};
    use kongruenz_memoire::RevocationsMemoire;

    let (Some(adresse), Some(mdp), Some(hote), Some(port)) = (
        env("KZ_KC_ADRESSE"),
        env("KZ_KC_MDP"),
        env("KZ_KC_HOTE_DECONNEXION"),
        env("KZ_KC_PORT_DECONNEXION"),
    ) else {
        return;
    };
    let certs = format!(
        "{}/protocol/openid-connect/certs",
        royaume(&adresse, "kz-essai")
    );
    let mut config = Configuration::new(royaume(&adresse, "kz-essai"), "kongruenz");
    config.audiences_deconnexion = vec!["kz-essai".to_owned()];
    let v = VerificateurKeycloak::new(
        Arc::new(JwksHttp::new(&certs).unwrap()),
        Arc::new(SystemClock),
        config,
    );
    let r = RevocationsMemoire::new(chrono::Duration::seconds(330));

    let recu = ecouter_une_requete(&hote, port.parse().unwrap());
    let (acces, rafraichissement) = connexion(&adresse, &mdp).await;
    let h = v.verifier(&acces).await.unwrap().habilitation;
    assert!(
        h.session.is_some(),
        "le jeton d'accès porte sa session (sid)"
    );

    // Un jeton d'accès posté comme `logout_token` ne révoque rien.
    assert_eq!(
        recevoir_deconnexion(&v, &r, &acces).await,
        Err(ErreurJeton::Invalide)
    );

    let fin = reqwest::Client::new()
        .post(format!(
            "{}/protocol/openid-connect/logout",
            royaume(&adresse, "kz-essai")
        ))
        .header("content-type", "application/x-www-form-urlencoded")
        .body(format!(
            "client_id=kz-essai&refresh_token={rafraichissement}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(fin.status().as_u16(), 204, "déconnexion");

    let (entete, corps) =
        tokio::task::spawn_blocking(move || recu.recv_timeout(std::time::Duration::from_secs(35)))
            .await
            .unwrap()
            .expect("aucun logout_token reçu de Keycloak");
    assert!(entete.starts_with("POST /v1/revocations "), "requête reçue");
    assert!(
        entete
            .to_ascii_lowercase()
            .contains("content-type: application/x-www-form-urlencoded"),
        "corps de formulaire"
    );
    let logout_token = corps
        .strip_prefix("logout_token=")
        .expect("champ logout_token");

    // Fausse déconnexion : signature altérée.
    let (tete, signature) = logout_token.rsplit_once('.').unwrap();
    let premier = if signature.starts_with('A') { 'B' } else { 'A' };
    let altere = format!("{tete}.{premier}{}", &signature[1..]);
    assert_eq!(
        recevoir_deconnexion(&v, &r, &altere).await,
        Err(ErreurJeton::Invalide)
    );
    // Attendre l'audience des jetons d'accès : Keycloak met le client de connexion (A-14).
    let mut sur_audience = Configuration::new(royaume(&adresse, "kz-essai"), "kongruenz");
    sur_audience.audiences_deconnexion = vec!["kongruenz".to_owned()];
    let mal_configure = VerificateurKeycloak::new(
        Arc::new(JwksHttp::new(&certs).unwrap()),
        Arc::new(SystemClock),
        sur_audience,
    );
    assert_eq!(
        recevoir_deconnexion(&mal_configure, &r, logout_token).await,
        Err(ErreurJeton::Invalide)
    );
    assert!(r.is_empty());
    assert_eq!(r.est_revoque(&h).await, Ok(false));

    recevoir_deconnexion(&v, &r, logout_token).await.unwrap();
    assert_eq!(r.est_revoque(&h).await, Ok(true));

    // Nouvelle connexion : nouvelle session, émise après, acceptée.
    let (suivant, _) = connexion(&adresse, &mdp).await;
    let h2 = v.verifier(&suivant).await.unwrap().habilitation;
    assert_ne!(h2.session, h.session);
    assert_eq!(r.est_revoque(&h2).await, Ok(false));
}
