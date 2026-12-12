//! # associe-http
//!
//! Adaptateur HTTP du rôle d'associé (story 2.3 ; contrat `docs/contrat/openapi.yaml`, ADR-013,
//! ADR-016 : actix-web). Il ne décide rien : il lit le jeton porteur par son port
//! [`VerificateurJeton`], lit le corps sous une borne de taille, puis délègue aux cas d'usage
//! (`associe-application`). Chaque refus est un `Refus` du contrat, sans écho de la charge ni du
//! jeton ; une panne technique répond 500 sans corps.
//!
//! Routes servies : `POST /v1/commandes`, `GET /v1/faits`,
//! `GET /v1/audit/{flux_type}/{flux_id}/verification`, `GET /sante`, `GET /pret`. Toute autre
//! méthode sur ces chemins est refusée (405), sans effet. `POST /v1/revocations` et
//! `GET /v1/schemas/{type}/{version}` attendent leurs ports (attente-associe B-9).

#![allow(
    clippy::future_not_send,
    reason = "actix-web sert chaque requête sur le fil de son ouvrier : HttpRequest n'est pas Send"
)]

use std::sync::Arc;

use actix_web::http::{StatusCode, header};
use actix_web::{HttpRequest, HttpResponse, web};
use associe_application::{CommandeRecue, Emetteur, ErreurCommande, Lecture, ServiceAssocie};
use async_trait::async_trait;
use kongruenz_contrat as contrat;
use kongruenz_contrat::CodeRefus;
use kongruenz_kernel::enveloppe::TraceId;
use kongruenz_kernel::time::Clock;
use serde::Deserialize;
use thiserror::Error;
use uuid::Uuid;

pub mod absents;

/// Borne du corps d'une commande : 16 Kio `[à confirmer, attente-associe B-6]`.
pub const BORNE_CORPS: usize = 16 * 1024;

/// Borne d'un jeton porteur, en octets (celle du `logout_token` du contrat).
pub const BORNE_JETON: usize = 8192;

/// Refus d'un jeton porteur par son vérificateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum RefusJeton {
    #[error("jeton invalide")]
    Invalide,
    #[error("jeton expiré")]
    Expire,
    #[error("jeton révoqué")]
    Revoque,
}

impl RefusJeton {
    /// Le code du contrat.
    #[must_use]
    pub const fn code(self) -> CodeRefus {
        match self {
            Self::Invalide => CodeRefus::JetonInvalide,
            Self::Expire => CodeRefus::JetonExpire,
            Self::Revoque => CodeRefus::JetonRevoque,
        }
    }
}

/// Vérification d'un jeton porteur (port de l'adaptateur ; le `VerificateurJeton` du noyau et la
/// vérification RS256 du lot 4 l'implémenteront, attente-associe B-2).
///
/// Un jeton vérifié rend son émetteur, et son habilitation est déposée sous son `jti`
/// (ADR-012) : le jeton lui-même n'entre jamais dans l'enveloppe.
#[async_trait]
pub trait VerificateurJeton: Send + Sync {
    /// Vérifie `jeton` (sans le préfixe `Bearer`).
    ///
    /// # Errors
    /// [`RefusJeton`] si le jeton n'est pas accepté.
    async fn verifier(&self, jeton: &str) -> Result<Emetteur, RefusJeton>;
}

/// Sonde de disponibilité (`/pret`) : base, signataire et clés publiques joignables.
#[async_trait]
pub trait Sonde: Send + Sync {
    /// Vrai si toutes les dépendances répondent.
    async fn pret(&self) -> bool;
}

/// Ce que l'adaptateur sert : les cas d'usage et ses ports d'entrée.
#[derive(Clone)]
pub struct Assemblage {
    pub service: Arc<ServiceAssocie>,
    pub lecture: Arc<Lecture>,
    pub jetons: Arc<dyn VerificateurJeton>,
    pub horloge: Arc<dyn Clock>,
    pub sonde: Arc<dyn Sonde>,
}

impl std::fmt::Debug for Assemblage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Assemblage").finish_non_exhaustive()
    }
}

/// Le statut HTTP d'un code de refus `[à confirmer, attente-associe B-6]`.
#[must_use]
pub const fn statut(code: CodeRefus) -> StatusCode {
    use CodeRefus as C;
    match code {
        C::SchemaInvalide | C::TypeInconnu | C::VocabulaireIncompatible => StatusCode::BAD_REQUEST,
        C::JetonAbsent | C::JetonInvalide | C::JetonExpire | C::JetonRevoque => {
            StatusCode::UNAUTHORIZED
        }
        C::HorsPortee | C::NiveauInsuffisant | C::ActeurNonHumain => StatusCode::FORBIDDEN,
        C::ConflitDeVersion => StatusCode::CONFLICT,
        C::ObjetInconnu | C::ObjetClos | C::ConflitNonEscalade => StatusCode::UNPROCESSABLE_ENTITY,
        C::SignataireIndisponible => StatusCode::SERVICE_UNAVAILABLE,
        C::FluxInconnu => StatusCode::NOT_FOUND,
    }
}

/// Un refus du contrat : le code seul, jamais d'écho.
#[must_use]
pub fn refus(code: CodeRefus) -> HttpResponse {
    HttpResponse::build(statut(code)).json(contrat::Refus { code })
}

/// Une panne technique : 500 sans corps (elle n'est pas un refus, B-6).
fn panne() -> HttpResponse {
    HttpResponse::InternalServerError().finish()
}

/// Le jeton porteur de l'en-tête `Authorization`, sans le préfixe.
fn jeton_porteur(req: &HttpRequest) -> Result<&str, CodeRefus> {
    let valeur = req
        .headers()
        .get(header::AUTHORIZATION)
        .ok_or(CodeRefus::JetonAbsent)?;
    let jeton = valeur
        .to_str()
        .ok()
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(CodeRefus::JetonInvalide)?;
    if jeton.is_empty() || jeton.len() > BORNE_JETON || !jeton.bytes().all(|o| o.is_ascii_graphic())
    {
        return Err(CodeRefus::JetonInvalide);
    }
    Ok(jeton)
}

/// L'émetteur d'une requête, ou le refus à rendre.
async fn authentifier(a: &Assemblage, req: &HttpRequest) -> Result<Emetteur, HttpResponse> {
    let jeton = jeton_porteur(req).map_err(refus)?;
    a.jetons.verifier(jeton).await.map_err(|r| refus(r.code()))
}

/// Une trace neuve quand la commande n'en porte pas.
fn trace_neuve() -> Option<TraceId> {
    TraceId::try_from(Uuid::now_v7().simple().to_string().as_str()).ok()
}

/// Relit le corps d'une commande : `type_inconnu` si `type` est un texte hors des dix types,
/// `schema_invalide` pour toute autre faute de forme (champ inconnu compris).
fn lire_commande(corps: &[u8]) -> Result<contrat::Commande, CodeRefus> {
    let valeur: serde_json::Value =
        serde_json::from_slice(corps).map_err(|_| CodeRefus::SchemaInvalide)?;
    if let Some(t) = valeur.get("type").and_then(serde_json::Value::as_str)
        && serde_json::from_value::<contrat::TypeMessage>(serde_json::Value::from(t)).is_err()
    {
        return Err(CodeRefus::TypeInconnu);
    }
    serde_json::from_value(valeur).map_err(|_| CodeRefus::SchemaInvalide)
}

fn json_attendu(req: &HttpRequest) -> bool {
    req.headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("application/json"))
}

fn rendre_erreur(e: ErreurCommande) -> HttpResponse {
    e.code().map_or_else(panne, refus)
}

/// `POST /v1/commandes`.
async fn soumettre(
    a: web::Data<Assemblage>,
    req: HttpRequest,
    corps: Result<web::Bytes, actix_web::Error>,
) -> HttpResponse {
    let emetteur = match authentifier(&a, &req).await {
        Ok(e) => e,
        Err(r) => return r,
    };
    let Ok(corps) = corps else {
        return refus(CodeRefus::SchemaInvalide);
    };
    if !json_attendu(&req) {
        return refus(CodeRefus::SchemaInvalide);
    }
    let commande = match lire_commande(&corps) {
        Ok(c) => c,
        Err(code) => return refus(code),
    };
    let Some(trace) = trace_neuve() else {
        return panne();
    };
    let recue = match CommandeRecue::depuis_contrat(commande, emetteur, a.horloge.now(), trace) {
        Ok(c) => c,
        Err(e) => return rendre_erreur(e),
    };
    match a.service.executer(recue).await {
        Ok(accuse) => accuse
            .vers_contrat()
            .map_or_else(panne, |c| HttpResponse::Accepted().json(c)),
        Err(e) => rendre_erreur(e),
    }
}

/// Paramètres de `GET /v1/faits` ; tout autre paramètre est une faute de forme.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ParamsFaits {
    apres: Option<u64>,
    limite: Option<usize>,
}

/// `GET /v1/faits`.
async fn lire_faits(a: web::Data<Assemblage>, req: HttpRequest) -> HttpResponse {
    if let Err(r) = authentifier(&a, &req).await {
        return r;
    }
    let Ok(p) = web::Query::<ParamsFaits>::from_query(req.query_string()) else {
        return refus(CodeRefus::SchemaInvalide);
    };
    match a.lecture.page_faits(p.apres, p.limite).await {
        Ok(page) => HttpResponse::Ok().json(page),
        Err(e) => e.code().map_or_else(panne, refus),
    }
}

/// `GET /v1/audit/{flux_type}/{flux_id}/verification`.
async fn verifier(
    a: web::Data<Assemblage>,
    req: HttpRequest,
    chemin: web::Path<(String, String)>,
) -> HttpResponse {
    if let Err(r) = authentifier(&a, &req).await {
        return r;
    }
    let (flux_type, flux_id) = chemin.into_inner();
    let Ok(t) = serde_json::from_value::<contrat::FluxType>(serde_json::Value::from(flux_type))
    else {
        return refus(CodeRefus::FluxInconnu);
    };
    let Ok(id) = Uuid::parse_str(&flux_id) else {
        return refus(CodeRefus::FluxInconnu);
    };
    match a.lecture.verifier_flux(t, id).await {
        Ok(v) => HttpResponse::Ok().json(v),
        Err(e) => e.code().map_or_else(panne, refus),
    }
}

/// `GET /sante` : le processus vit. Aucun corps, aucune configuration.
async fn sante() -> HttpResponse {
    HttpResponse::Ok().finish()
}

/// `GET /pret` : 200 si les dépendances répondent, 503 sinon. Aucun corps.
async fn pret(a: web::Data<Assemblage>) -> HttpResponse {
    if a.sonde.pret().await {
        HttpResponse::Ok().finish()
    } else {
        HttpResponse::ServiceUnavailable().finish()
    }
}

/// Monte les routes du contrat, servies par `assemblage`.
pub fn configurer(cfg: &mut web::ServiceConfig, assemblage: web::Data<Assemblage>) {
    cfg.app_data(assemblage)
        .app_data(web::PayloadConfig::new(BORNE_CORPS))
        .service(web::resource("/v1/commandes").route(web::post().to(soumettre)))
        .service(web::resource("/v1/faits").route(web::get().to(lire_faits)))
        .service(
            web::resource("/v1/audit/{flux_type}/{flux_id}/verification")
                .route(web::get().to(verifier)),
        )
        .service(web::resource("/sante").route(web::get().to(sante)))
        .service(web::resource("/pret").route(web::get().to(pret)));
}

/// Lance le serveur sur `adresse` jusqu'à son arrêt (le binaire de la tranche l'appelle).
///
/// # Errors
/// L'adresse ne peut être écoutée.
pub fn servir(assemblage: Assemblage, adresse: &str) -> std::io::Result<()> {
    let donnees = web::Data::new(assemblage);
    actix_web::rt::System::new().block_on(
        actix_web::HttpServer::new(move || {
            let d = donnees.clone();
            actix_web::App::new().configure(move |cfg| configurer(cfg, d))
        })
        .bind(adresse)?
        .run(),
    )
}
