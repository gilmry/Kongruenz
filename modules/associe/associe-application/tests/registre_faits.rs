//! Story 3.1 (décision A9) : `harness/registre-faits.sh` écrit exactement un `PageFaits` du
//! contrat, par écriture atomique ; un échec laisse l'ancien registre intact.
//!
//! La route `GET /v1/faits` de l'adaptateur HTTP attend la story 2.3 (arrêt B-1). Le script est
//! donc rejoué ici contre un serveur d'essai, dans son propre fil, qui sert une page produite par
//! la vraie lecture de la vue et refuse toute requête sans le jeton attendu.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

mod commun;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use commun::*;
use kongruenz_contrat::PageFaits;
use kongruenz_kernel::enveloppe::NatureActeur;
use serde_json::Value;

/// Jeton de lecture fictif, assemblé au test (aucun jeton littéral dans le dépôt).
fn jeton() -> String {
    ["lecture", "fictive", &id().simple().to_string()].join(".")
}

/// Un serveur d'essai : rend `(statut, corps)` à chaque requête qui porte `Bearer <jeton>`,
/// 401 sinon. Rend l'adresse de base.
fn servir(jeton: String, statut: u16, corps: String, requetes: usize) -> String {
    let ecoute = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = format!("http://{}", ecoute.local_addr().unwrap());
    std::thread::spawn(move || {
        for flux in ecoute.incoming().take(requetes) {
            let mut flux = flux.unwrap();
            let mut lecteur = BufReader::new(flux.try_clone().unwrap());
            let mut autorise = false;
            let mut premiere = String::new();
            lecteur.read_line(&mut premiere).unwrap();
            loop {
                let mut l = String::new();
                lecteur.read_line(&mut l).unwrap();
                if l == "\r\n" || l.is_empty() {
                    break;
                }
                if l.trim_end() == format!("Authorization: Bearer {jeton}") {
                    autorise = true;
                }
            }
            let bonne_route = premiere.starts_with("GET /v1/faits?limite=");
            let (s, c) = if autorise && bonne_route {
                (statut, corps.clone())
            } else {
                (401, r#"{"code":"jeton_absent"}"#.to_owned())
            };
            write!(
                flux,
                "HTTP/1.1 {s} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{c}",
                c.len()
            )
            .unwrap();
        }
    });
    adresse
}

fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../harness/registre-faits.sh")
}

fn lancer(dest: &Path, url: &str, jeton: &str) -> Output {
    Command::new("bash")
        .arg(script())
        .arg(dest)
        .env("KZ_URL", url)
        .env("KZ_JETON_LECTURE", jeton)
        .env_remove("KZ_JETON_LECTURE_FICHIER")
        .output()
        .unwrap()
}

fn repertoire(nom: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("kz-registre-{nom}-{}", id().simple()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Une vraie page de la vue : une proposition, un consentement, un conflit en attente.
async fn page_reelle() -> String {
    let b = Banc::avec_vue();
    let a = b.emetteur(1, NatureActeur::Personne).await;
    let p = id();
    b.executer(proposer(id(), p), &a).await.unwrap();
    b.executer(consentir(id(), p), &a).await.unwrap();
    b.executer(signaler(id(), id()), &a).await.unwrap();
    serde_json::to_string(&b.lecture.page_faits(None, Some(200)).await.unwrap()).unwrap()
}

fn fichiers(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(d)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

// @happy — le registre écrit est exactement un PageFaits : valide contre le schéma du contrat,
// relu par le type fermé, égal à la page servie ; le jeton n'y est pas.
#[tokio::test]
async fn le_registre_est_exactement_un_page_faits_du_contrat() {
    let corps = page_reelle().await;
    let j = jeton();
    let url = servir(j.clone(), 200, corps.clone(), 1);
    let d = repertoire("happy");
    let sortie = lancer(&d, &url, &j);
    assert!(sortie.status.success(), "{sortie:?}");
    assert_eq!(
        fichiers(&d),
        ["registre-faits.json"],
        "aucun temporaire laissé"
    );
    let ecrit = std::fs::read_to_string(d.join("registre-faits.json")).unwrap();
    let valeur: Value = serde_json::from_str(&ecrit).unwrap();
    valider_page(&valeur);
    let relue: PageFaits = serde_json::from_value(valeur.clone()).unwrap();
    assert_eq!(serde_json::to_value(relue).unwrap(), valeur);
    assert_eq!(valeur, serde_json::from_str::<Value>(&corps).unwrap());
    let traces = format!(
        "{ecrit}{}{}",
        String::from_utf8_lossy(&sortie.stdout),
        String::from_utf8_lossy(&sortie.stderr)
    );
    assert!(!traces.contains(&j), "le jeton ne sort jamais");
    std::fs::remove_dir_all(d).unwrap();
}

// @negative — statut d'erreur, service injoignable, corps hors forme, jeton absent : chaque
// échec sort ≠ 0 et laisse l'ancien registre intact, sans temporaire.
#[tokio::test]
async fn un_echec_laisse_l_ancien_registre_intact() {
    let corps = page_reelle().await;
    let j = jeton();
    let d = repertoire("echec");
    let url = servir(j.clone(), 200, corps.clone(), 1);
    assert!(lancer(&d, &url, &j).status.success());
    let avant = std::fs::read(d.join("registre-faits.json")).unwrap();

    let hors_forme = r#"{"faits":[],"chaine":{"derniere_verification":"2026-12-12T10:00:00Z","resultat":"intacte"},"commentaire":"x"}"#;
    let cas: Vec<(&str, String, String)> = vec![
        (
            // Un corps bien formé sous un statut d'erreur : seul le statut le fait refuser.
            "statut 500",
            servir(j.clone(), 500, corps, 1),
            j.clone(),
        ),
        (
            "hors forme",
            servir(j.clone(), 200, hors_forme.into(), 1),
            j.clone(),
        ),
        (
            "pas du JSON",
            servir(j.clone(), 200, "<html>".into(), 1),
            j.clone(),
        ),
        (
            "mauvais jeton",
            servir(j.clone(), 200, "{}".into(), 1),
            jeton(),
        ),
        ("injoignable", "http://127.0.0.1:9".into(), j),
    ];
    for (nom, url, jeton_envoye) in cas {
        let sortie = lancer(&d, &url, &jeton_envoye);
        assert!(!sortie.status.success(), "{nom} : sortie 0 inattendue");
        assert_eq!(
            std::fs::read(d.join("registre-faits.json")).unwrap(),
            avant,
            "{nom} : ancien registre modifié"
        );
        assert_eq!(
            fichiers(&d),
            ["registre-faits.json"],
            "{nom} : temporaire laissé"
        );
    }
    let sans_jeton = Command::new("bash")
        .arg(script())
        .arg(&d)
        .env("KZ_URL", "http://127.0.0.1:9")
        .env_remove("KZ_JETON_LECTURE")
        .env_remove("KZ_JETON_LECTURE_FICHIER")
        .output()
        .unwrap();
    assert!(!sans_jeton.status.success());
    std::fs::remove_dir_all(d).unwrap();
}
