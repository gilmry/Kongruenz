//! Doubles de l'adaptateur HTTP : un vérificateur de jetons fictifs et une sonde, branchés sur le
//! banc des cas d'usage (`associe-application/tests/commun`).
#![allow(
    dead_code,
    reason = "chaque fichier de test n'utilise qu'une partie des doubles"
)]
#![allow(
    clippy::future_not_send,
    reason = "le service de test d'actix-web tourne sur le fil du test : ses types ne sont pas Send"
)]

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use actix_web::http::StatusCode;
use actix_web::test::{self, TestRequest};
use actix_web::{App, web};
use associe_application::Emetteur;
use associe_http::{Assemblage, RefusJeton, Revocations, Sonde, VerificateurJeton, configurer};
use async_trait::async_trait;
use kongruenz_kernel::time::FixedClock;
use serde_json::Value;
use uuid::Uuid;

use crate::commun::Banc;

/// Jetons fictifs : un texte aléatoire par émetteur, révocable. Aucun jeton littéral au dépôt.
#[derive(Debug, Default)]
pub struct Jetons {
    table: Mutex<HashMap<String, Emetteur>>,
    revoques: Mutex<HashSet<String>>,
}

impl Jetons {
    /// Émet un jeton fictif pour `e`.
    pub fn emettre(&self, e: &Emetteur) -> String {
        let j = ["fictif", &Uuid::now_v7().simple().to_string()].join(".");
        self.table.lock().unwrap().insert(j.clone(), e.clone());
        j
    }

    /// Révoque `jeton`.
    pub fn revoquer(&self, jeton: &str) {
        self.revoques.lock().unwrap().insert(jeton.to_owned());
    }
}

#[async_trait]
impl VerificateurJeton for Jetons {
    async fn verifier(&self, jeton: &str) -> Result<Emetteur, RefusJeton> {
        if self.revoques.lock().unwrap().contains(jeton) {
            return Err(RefusJeton::Revoque);
        }
        self.table
            .lock()
            .unwrap()
            .get(jeton)
            .cloned()
            .ok_or(RefusJeton::Invalide)
    }
}

/// Double du port de révocation : un `logout_token` égal à un jeton émis le révoque (le vrai
/// port vérifiera un jeton signé de Keycloak, lot 4).
#[async_trait]
impl Revocations for Jetons {
    async fn inscrire(&self, logout_token: &str) -> Result<(), RefusJeton> {
        if !self.table.lock().unwrap().contains_key(logout_token) {
            return Err(RefusJeton::Invalide);
        }
        self.revoquer(logout_token);
        Ok(())
    }
}

/// Sonde fixe.
#[derive(Debug, Clone, Copy)]
pub struct Pret(pub bool);

#[async_trait]
impl Sonde for Pret {
    async fn pret(&self) -> bool {
        self.0
    }
}

/// L'assemblage servi par l'adaptateur, sur le banc `b`.
pub fn assemblage(b: &Banc, jetons: Arc<Jetons>) -> Assemblage {
    Assemblage {
        service: b.service.clone(),
        lecture: b.lecture.clone(),
        jetons: jetons.clone(),
        horloge: Arc::new(FixedClock::new(b.maintenant)),
        sonde: Arc::new(Pret(true)),
        revocations: jetons,
        modules: Vec::new(),
        deploiements: None,
    }
}

/// Envoie `req` à l'adaptateur monté sur `a` ; rend le statut et le corps brut.
pub async fn envoyer(a: &Assemblage, req: TestRequest) -> (StatusCode, Vec<u8>) {
    let donnees = web::Data::new(a.clone());
    let app = test::init_service(App::new().configure(move |c| configurer(c, donnees))).await;
    let r = test::call_service(&app, req.to_request()).await;
    let statut = r.status();
    (statut, test::read_body(r).await.to_vec())
}

/// Une commande `POST /v1/commandes` portant `jeton`.
pub fn commande(jeton: &str, corps: &Value) -> TestRequest {
    TestRequest::post()
        .uri("/v1/commandes")
        .insert_header(("Authorization", format!("Bearer {jeton}")))
        .set_json(corps)
}

/// Juge `valeur` contre le schéma `<nom>.1.json` du contrat (formats compris).
pub fn valider(nom: &str, valeur: &Value) {
    let racine = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../docs/contrat/schemas");
    let schema: Value =
        serde_json::from_str(&std::fs::read_to_string(format!("{racine}/{nom}.1.json")).unwrap())
            .unwrap();
    let v = jsonschema::options()
        .should_validate_formats(true)
        .build(&schema)
        .unwrap();
    let erreurs: Vec<String> = v.iter_errors(valeur).map(|e| e.to_string()).collect();
    assert!(erreurs.is_empty(), "{nom} hors schéma : {erreurs:?}");
}
