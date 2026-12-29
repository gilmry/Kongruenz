//! Story 0.3 : le binaire de la tranche démarre et ne monte que le noyau, les bus et l'associé.
//! Story 2.3 : il sert le contrat HTTP ; tant que les adaptateurs réels manquent, il refuse fermé
//! (aucun jeton accepté, `/pret` à 503).
//!
//! Le binaire sert jusqu'à son arrêt : le test le lance sur un port libre, borne chaque attente
//! (30 s au plus en tout) et le tue par un garde `Drop`, même en cas d'échec.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec de lancement est l'échec voulu"
)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Délai total accordé au test.
const DELAI: Duration = Duration::from_secs(30);

/// Tue l'enfant quand le test se termine, qu'il réussisse ou échoue.
struct Garde(Child);

impl Drop for Garde {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn reste(debut: Instant) -> Duration {
    DELAI
        .checked_sub(debut.elapsed())
        .expect("délai de 30 s dépassé")
}

/// Un `GET` HTTP/1.1 minimal ; rend la ligne de statut et le corps.
fn get(adresse: &str, chemin: &str, debut: Instant) -> (String, String) {
    let mut flux = loop {
        if let Ok(f) = TcpStream::connect(adresse) {
            break f;
        }
        reste(debut);
        std::thread::sleep(Duration::from_millis(50));
    };
    flux.set_read_timeout(Some(reste(debut))).unwrap();
    flux.set_write_timeout(Some(reste(debut))).unwrap();
    write!(
        flux,
        "GET {chemin} HTTP/1.1\r\nHost: {adresse}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut reponse = String::new();
    flux.read_to_string(&mut reponse).unwrap();
    let (tete, corps) = reponse.split_once("\r\n\r\n").unwrap_or((&reponse, ""));
    (
        tete.lines().next().unwrap_or_default().to_owned(),
        corps.to_owned(),
    )
}

/// @happy : le binaire démarre, annonce ce qu'il monte et sert le contrat ; @security : sans
/// adaptateurs réels, il refuse fermé et `/pret` répond 503, sans corps.
#[test]
fn demarre_annonce_les_modules_et_sert_ferme() {
    let debut = Instant::now();
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let adresse = format!("127.0.0.1:{port}");
    let mut garde = Garde(
        Command::new(env!("CARGO_BIN_EXE_kongruenz-monolith"))
            .env("KZ_ECOUTE", &adresse)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let sortie = garde.0.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for ligne in BufReader::new(sortie).lines().map_while(Result::ok) {
            if tx.send(ligne).is_err() {
                break;
            }
        }
    });
    let ligne = loop {
        let l = rx
            .recv_timeout(reste(debut))
            .expect("aucune annonce dans le délai");
        if l.starts_with("modules montés : ") {
            break l;
        }
    };
    assert_eq!(
        ligne,
        "modules montés : noyau, bus, associe, deploiement, entite, http"
    );

    let (statut, corps) = get(&adresse, "/sante", debut);
    assert!(statut.contains(" 200 "), "{statut}");
    assert!(corps.is_empty());
    let (statut, corps) = get(&adresse, "/pret", debut);
    assert!(statut.contains(" 503 "), "{statut}");
    assert!(corps.is_empty());
    let (statut, corps) = get(&adresse, "/v1/faits", debut);
    assert!(statut.contains(" 401 "), "{statut}");
    assert_eq!(corps, r#"{"code":"jeton_absent"}"#);
    // Story L.3b : la vue des demandes est servie, sous le même refus sans jeton.
    let (statut, corps) = get(
        &adresse,
        "/v1/deploiements/0193b8a0-0000-7000-8000-000000000003",
        debut,
    );
    assert!(statut.contains(" 401 "), "{statut}");
    assert_eq!(corps, r#"{"code":"jeton_absent"}"#);
    assert!(
        garde.0.try_wait().unwrap().is_none(),
        "le binaire doit servir jusqu'à son arrêt"
    );
}

/// Story 4.5b, @security : une configuration partielle des adaptateurs réels n'est jamais
/// complétée par des ports absents ni par des valeurs de démonstration. Le binaire refuse de
/// démarrer, nomme la variable qui manque et ne répète aucune valeur reçue (ni l'adresse de
/// la base, ni le jeton d'OpenBao).
#[test]
fn configuration_partielle_refusee_sans_echo() {
    let debut = Instant::now();
    let semee = "valeur-semee-fictive-7f3a";
    let mut enfant = Command::new(env!("CARGO_BIN_EXE_kongruenz-monolith"))
        .env("KZ_ECOUTE", "127.0.0.1:0")
        .env(
            "KZ_BASE_URL",
            format!("postgresql://fictif:{semee}@hote.invalid/base"),
        )
        .env("KZ_BAO_JETON", semee)
        .env_remove("KZ_BAO_ADRESSE")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let statut = loop {
        if let Some(s) = enfant.try_wait().unwrap() {
            break s;
        }
        reste(debut);
        std::thread::sleep(Duration::from_millis(50));
    };
    let mut sortie = String::new();
    enfant
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut sortie)
        .unwrap();
    enfant
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut sortie)
        .unwrap();
    assert!(!statut.success(), "{sortie}");
    assert!(sortie.contains("KZ_BAO_ADRESSE"), "{sortie}");
    assert!(
        !sortie.contains(semee),
        "une valeur reçue est répétée : {sortie}"
    );
}
