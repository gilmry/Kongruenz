//! Story 3.1 (décision A9) : `harness/registre-faits.sh` écrit exactement un `PageFaits` du
//! contrat, par écriture atomique ; un échec laisse l'ancien registre intact.
//!
//! Le script est rejoué contre le **vrai adaptateur** (`GET /v1/faits`, actix-web) servi sur un
//! port local : page réelle, jeton refusé (401), journal en panne (500 sans corps). Un serveur
//! d'essai, dans son propre fil, ne sert plus que les réponses que l'adaptateur ne produit
//! jamais : une page bien formée sous un statut d'erreur, un corps hors forme, un corps qui n'est
//! pas du JSON. Elles prouvent les gardes du script lui-même.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

#[path = "../../associe-application/tests/commun/mod.rs"]
mod commun;
mod commun_http;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Arc;
use std::time::Duration;

use actix_web::dev::ServerHandle;
use actix_web::{App, HttpServer, web};
use associe_application::lecture::SourceTrousseau;
use associe_application::{Accuse, ErreurJournal, JournalAudit, Lecture};
use associe_http::{Assemblage, configurer};
use async_trait::async_trait;
use commun::*;
use commun_http::*;
use kongruenz_contrat::PageFaits;
use kongruenz_kernel::audit::EntreeAudit;
use kongruenz_kernel::enveloppe::{MessageId, NatureActeur};
use kongruenz_kernel::event_store::StreamId;
use kongruenz_kernel::time::FixedClock;
use serde_json::Value;

/// Délai accordé à chaque test.
const DELAI: Duration = Duration::from_secs(30);

/// Délai d'un passage du script (curl se borne lui-même à 10 s).
const DELAI_SCRIPT: &str = "20";

/// Arrête le serveur quand le test se termine, qu'il réussisse ou échoue.
struct Garde(ServerHandle);

impl Drop for Garde {
    fn drop(&mut self) {
        drop(actix_web::rt::spawn(self.0.stop(false)));
    }
}

/// Sert `a` sur un port local libre ; rend l'adresse de base et le garde qui l'arrête.
fn servir(a: Assemblage) -> (String, Garde) {
    let ecoute = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = format!("http://{}", ecoute.local_addr().unwrap());
    let donnees = web::Data::new(a);
    let serveur = HttpServer::new(move || {
        let d = donnees.clone();
        App::new().configure(move |c| configurer(c, d))
    })
    .workers(1)
    .disable_signals()
    .listen(ecoute)
    .unwrap()
    .run();
    let poignee = serveur.handle();
    actix_web::rt::spawn(serveur);
    (adresse, Garde(poignee))
}

/// Un journal en panne : toute lecture échoue (le vrai adaptateur répond alors 500).
struct JournalEnPanne;

#[async_trait]
impl JournalAudit for JournalEnPanne {
    async fn charger(&self, _f: &StreamId) -> Result<Vec<EntreeAudit>, ErreurJournal> {
        Err(ErreurJournal::Indisponible)
    }
    async fn deja_traite(&self, _c: MessageId) -> Result<Option<Accuse>, ErreurJournal> {
        Err(ErreurJournal::Indisponible)
    }
    async fn ajouter(
        &self,
        _e: EntreeAudit,
        _c: MessageId,
        _a: Accuse,
    ) -> Result<u64, ErreurJournal> {
        Err(ErreurJournal::Indisponible)
    }
    async fn marquer(&self, _c: MessageId, _a: Accuse) -> Result<(), ErreurJournal> {
        Err(ErreurJournal::Indisponible)
    }
    async fn lire(&self, _a: u64, _l: usize) -> Result<Vec<(u64, EntreeAudit)>, ErreurJournal> {
        Err(ErreurJournal::Indisponible)
    }
}

/// Un serveur d'essai : rend `(statut, corps)` à chaque requête qui porte `Bearer <jeton>`,
/// 401 sinon. Il ne sert que des réponses que le vrai adaptateur ne produit pas.
fn servir_essai(jeton: String, statut: u16, corps: String) -> String {
    let ecoute = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = format!("http://{}", ecoute.local_addr().unwrap());
    std::thread::spawn(move || {
        if let Some(flux) = ecoute.incoming().next() {
            let mut flux = flux.unwrap();
            let mut lecteur = BufReader::new(flux.try_clone().unwrap());
            let mut autorise = false;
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
            let (s, c) = if autorise {
                (statut, corps)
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

/// Lance le script hors du fil de l'exécuteur (il attend la réponse du serveur), borné à
/// [`DELAI_SCRIPT`] secondes par `timeout`, qui le tue au-delà.
async fn lancer(dest: &Path, url: &str, jeton: &str) -> Output {
    let (dest, url, jeton) = (dest.to_owned(), url.to_owned(), jeton.to_owned());
    actix_web::rt::task::spawn_blocking(move || {
        Command::new("timeout")
            .arg(DELAI_SCRIPT)
            .arg("bash")
            .arg(script())
            .arg(dest)
            .env("KZ_URL", url)
            .env("KZ_JETON_LECTURE", jeton)
            .env_remove("KZ_JETON_LECTURE_FICHIER")
            .output()
            .unwrap()
    })
    .await
    .unwrap()
}

fn repertoire(nom: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("kz-registre-{nom}-{}", id().simple()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn fichiers(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(d)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

/// Un banc avec une proposition consentie et un conflit en attente, et le jeton d'un associé.
async fn banc_peuple() -> (Banc, Arc<Jetons>, String) {
    let b = Banc::avec_vue();
    let jetons = Arc::new(Jetons::default());
    let e = b.emetteur(1, NatureActeur::Personne).await;
    let p = id();
    b.executer(proposer(id(), p), &e).await.unwrap();
    b.executer(consentir(id(), p), &e).await.unwrap();
    b.executer(signaler(id(), id()), &e).await.unwrap();
    let j = jetons.emettre(&e);
    (b, jetons, j)
}

// @happy — le registre écrit depuis le vrai `GET /v1/faits` est exactement un PageFaits :
// valide contre le schéma du contrat, relu par le type fermé, égal à la lecture de la vue ; le
// jeton n'y est pas.
#[actix_web::test]
async fn le_registre_est_exactement_un_page_faits_du_contrat() {
    actix_web::rt::time::timeout(DELAI, registre_ecrit())
        .await
        .expect("délai de 30 s dépassé");
}

async fn registre_ecrit() {
    let (b, jetons, j) = banc_peuple().await;
    let (url, poignee) = servir(assemblage(&b, jetons));
    let d = repertoire("happy");
    let sortie = lancer(&d, &url, &j).await;
    assert!(sortie.status.success(), "{sortie:?}");
    assert_eq!(
        fichiers(&d),
        ["registre-faits.json"],
        "aucun temporaire laissé"
    );
    let ecrit = std::fs::read_to_string(d.join("registre-faits.json")).unwrap();
    let valeur: Value = serde_json::from_str(&ecrit).unwrap();
    valider("PageFaits", &valeur);
    let relue: PageFaits = serde_json::from_value(valeur.clone()).unwrap();
    assert_eq!(serde_json::to_value(relue).unwrap(), valeur);
    let attendue = b.lecture.page_faits(None, Some(200)).await.unwrap();
    assert_eq!(valeur, serde_json::to_value(attendue).unwrap());
    assert_eq!(valeur["faits"].as_array().unwrap().len(), 3);
    let traces = format!(
        "{ecrit}{}{}",
        String::from_utf8_lossy(&sortie.stdout),
        String::from_utf8_lossy(&sortie.stderr)
    );
    assert!(!traces.contains(&j), "le jeton ne sort jamais");
    drop(poignee);
    std::fs::remove_dir_all(d).unwrap();
}

// @negative — jeton refusé (401), journal en panne (500), statut d'erreur sous une page bien
// formée, corps hors forme, corps qui n'est pas du JSON, service injoignable, jeton absent :
// chaque échec sort ≠ 0 et laisse l'ancien registre intact, sans temporaire.
#[actix_web::test]
async fn un_echec_laisse_l_ancien_registre_intact() {
    actix_web::rt::time::timeout(DELAI, echecs())
        .await
        .expect("délai de 30 s dépassé");
}

async fn echecs() {
    let (b, jetons, j) = banc_peuple().await;
    let a = assemblage(&b, jetons);
    let (url, poignee) = servir(a.clone());
    let d = repertoire("echec");
    assert!(lancer(&d, &url, &j).await.status.success());
    let avant = std::fs::read(d.join("registre-faits.json")).unwrap();
    let page = std::fs::read_to_string(d.join("registre-faits.json")).unwrap();

    let mut en_panne = a.clone();
    let source = b.signataire.clone();
    let trousseau: SourceTrousseau = Arc::new(move || source.trousseau());
    en_panne.lecture = Arc::new(Lecture::new(
        Arc::new(JournalEnPanne),
        b.projection.clone(),
        trousseau,
        Arc::new(FixedClock::new(b.maintenant)),
    ));
    let (url_panne, poignee_panne) = servir(en_panne);

    let hors_forme = r#"{"faits":[],"chaine":{"derniere_verification":"2026-12-12T10:00:00Z","resultat":"intacte"},"commentaire":"x"}"#;
    let cas: Vec<(&str, String, String)> = vec![
        (
            "jeton refusé (401 réel)",
            url.clone(),
            "fictif.inconnu".to_owned(),
        ),
        ("journal en panne (500 réel)", url_panne, j.clone()),
        // Une page bien formée sous un statut d'erreur : seul le statut la fait refuser.
        (
            "statut 500, page bien formée",
            servir_essai(j.clone(), 500, page),
            j.clone(),
        ),
        (
            "hors forme",
            servir_essai(j.clone(), 200, hors_forme.into()),
            j.clone(),
        ),
        (
            "pas du JSON",
            servir_essai(j.clone(), 200, "<html>".into()),
            j.clone(),
        ),
        ("injoignable", "http://127.0.0.1:9".into(), j.clone()),
    ];
    for (nom, url, jeton_envoye) in cas {
        let sortie = lancer(&d, &url, &jeton_envoye).await;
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
    let d2 = d.clone();
    let sans_jeton = actix_web::rt::task::spawn_blocking(move || {
        Command::new("timeout")
            .arg(DELAI_SCRIPT)
            .arg("bash")
            .arg(script())
            .arg(&d2)
            .env("KZ_URL", "http://127.0.0.1:9")
            .env_remove("KZ_JETON_LECTURE")
            .env_remove("KZ_JETON_LECTURE_FICHIER")
            .output()
            .unwrap()
    })
    .await
    .unwrap();
    assert!(!sans_jeton.status.success());
    drop((poignee, poignee_panne));
    std::fs::remove_dir_all(d).unwrap();
}
