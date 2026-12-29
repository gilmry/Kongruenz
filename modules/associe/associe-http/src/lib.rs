//! # associe-http
//!
//! Adaptateur HTTP du rôle d'associé (story 2.3 ; contrat `docs/contrat/openapi.yaml`, ADR-013,
//! ADR-016 : actix-web). Il ne décide rien : il lit le jeton porteur par son port
//! [`VerificateurJeton`], lit le corps sous une borne de taille, puis délègue aux cas d'usage
//! (`associe-application`). Chaque refus est un `Refus` du contrat, sans écho de la charge ni du
//! jeton ; une panne technique répond 500 sans corps.
//!
//! Routes servies : toutes celles du contrat. `POST /v1/commandes` (les commandes d'un autre
//! module, le déploiement consenti, y sont aiguillées vers lui par le port [`ModuleCommandes`],
//! story L.3), `GET /v1/faits`,
//! `GET /v1/audit/{flux_type}/{flux_id}/verification`, `GET /v1/deploiements/{demande_id}` (la vue
//! d'une demande de déploiement, servie par le port [`LectureDeploiement`], story L.3b),
//! `GET /v1/entites/{entite_id}` et `GET /v1/entites/{entite_id}/decisions/{decision_id}` (story
//! E0.2 : jeton vérifié, puis 404 tant qu'aucune entité n'existe ; la vue vient en E5.1),
//! `POST /v1/revocations` (par le port
//! [`Revocations`]), `GET /v1/schemas/{type}/{version}` (schémas embarqués à la compilation),
//! `GET /sante` et `GET /pret`. Toute autre méthode sur ces chemins est refusée (405), sans effet.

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
use kongruenz_kernel::time::{Clock, OccurredAt};
use serde::Deserialize;
use thiserror::Error;
use uuid::Uuid;

pub mod absents;
pub mod ponts;

/// Borne du corps d'une commande : 16 Kio `[à confirmer, attente-associe B-6]`.
pub const BORNE_CORPS: usize = 16 * 1024;

/// Borne d'un jeton porteur, en octets (celle du `logout_token` du contrat).
pub const BORNE_JETON: usize = 8192;

/// Refus d'un jeton porteur par son vérificateur, ou sa panne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
pub enum RefusJeton {
    #[error("jeton invalide")]
    Invalide,
    #[error("jeton expiré")]
    Expire,
    #[error("jeton révoqué")]
    Revoque,
    /// Les clés du royaume ou un registre ne répondent pas : ce n'est pas un refus (500 sans
    /// corps, B-6), jamais un 401.
    #[error("vérification indisponible")]
    Indisponible,
}

impl RefusJeton {
    /// Le code du contrat ; `None` pour une panne.
    #[must_use]
    pub const fn code(self) -> Option<CodeRefus> {
        match self {
            Self::Invalide => Some(CodeRefus::JetonInvalide),
            Self::Expire => Some(CodeRefus::JetonExpire),
            Self::Revoque => Some(CodeRefus::JetonRevoque),
            Self::Indisponible => None,
        }
    }
}

/// Vérification d'un jeton porteur (port de l'adaptateur ; le `VerificateurJeton` du noyau,
/// Keycloak en RS256, l'implémente par [`ponts::JetonsNoyau`], story 4.5b).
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

/// Inscription d'une révocation reçue par déconnexion back-channel (`POST /v1/revocations`,
/// SEC-013). Le port `Revocations` du noyau (I-2, story 1.10) l'implémente par
/// [`ponts::RevocationsNoyau`] (story 4.5b).
#[async_trait]
pub trait Revocations: Send + Sync {
    /// Vérifie `logout_token` comme un jeton, puis inscrit le sujet ou la session qu'il désigne.
    ///
    /// # Errors
    /// [`RefusJeton`] si le `logout_token` n'est pas accepté ; rien n'est inscrit.
    async fn inscrire(&self, logout_token: &str) -> Result<(), RefusJeton>;
}

/// Un autre module dont les commandes arrivent par la même route (`POST /v1/commandes`,
/// ADR-013) : le déploiement consenti (ADR-019, story L.3). L'adaptateur l'aiguille sur le type
/// fermé de la commande, après le jeton et la forme, avant tout cas d'usage de l'associé.
///
/// Une commande qu'un module prend ne passe jamais par l'associé ; une commande qu'aucun module
/// ne prend va à l'associé, qui refuse ce qui n'est pas à lui (`type_inconnu`).
#[async_trait]
pub trait ModuleCommandes: Send + Sync {
    /// Vrai si `t` est un type de ce module.
    fn prend(&self, t: contrat::TypeMessage) -> bool;

    /// Traite la commande d'un émetteur vérifié et rend son accusé.
    ///
    /// # Errors
    /// Le code de refus du contrat, ou `None` pour une panne technique (500 sans corps).
    async fn executer(
        &self,
        commande: contrat::Commande,
        emetteur: Emetteur,
        maintenant: OccurredAt,
        trace: TraceId,
    ) -> Result<contrat::Accuse, Option<CodeRefus>>;
}

/// La lecture d'une demande de déploiement est indisponible (magasin d'audit) : une panne, pas un
/// refus (500 sans corps).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
#[error("lecture indisponible")]
pub struct LectureIndisponible;

/// La vue des demandes d'un autre module, le déploiement consenti (`GET
/// /v1/deploiements/{demande_id}`, contrat v0.4.0, story L.3b). L'adaptateur vérifie le jeton
/// porteur d'abord, comme pour les autres lectures, sans portée.
#[async_trait]
pub trait LectureDeploiement: Send + Sync {
    /// La demande `demande_id`, ou `None` si la vue ne la connaît pas.
    ///
    /// # Errors
    /// [`LectureIndisponible`] pour une panne technique.
    async fn demande(
        &self,
        demande_id: Uuid,
    ) -> Result<Option<contrat::Deploiement>, LectureIndisponible>;
}

/// Ce que l'adaptateur sert : les cas d'usage et ses ports d'entrée.
#[derive(Clone)]
pub struct Assemblage {
    pub service: Arc<ServiceAssocie>,
    pub lecture: Arc<Lecture>,
    pub jetons: Arc<dyn VerificateurJeton>,
    pub horloge: Arc<dyn Clock>,
    pub sonde: Arc<dyn Sonde>,
    pub revocations: Arc<dyn Revocations>,
    /// Les autres modules servis par la route des commandes (story L.3) ; vide : l'associé seul.
    pub modules: Vec<Arc<dyn ModuleCommandes>>,
    /// La vue des demandes de déploiement (story L.3b) ; absente : toute demande est inconnue.
    pub deploiements: Option<Arc<dyn LectureDeploiement>>,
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
        // Contrat v0.4.0 (story L.3b) : un acte du déploiement refusé à cet acteur, 403 ; un état
        // ou une cible qui ne le permettent pas, 422 (attente-l3b, L3b-3). Contrat v0.5.0 (story
        // E0.2) : les codes de l'entité suivent la même règle.
        C::HorsPortee
        | C::NiveauInsuffisant
        | C::ActeurNonHumain
        | C::NatureNonAdmise
        | C::MemeDemandeur
        | C::SansTitre => StatusCode::FORBIDDEN,
        C::ConflitDeVersion => StatusCode::CONFLICT,
        C::ObjetInconnu
        | C::ObjetClos
        | C::ConflitNonEscalade
        | C::NonAutorisee
        | C::CibleDifferente
        | C::VoixDejaExprimee
        | C::DecisionNonAdoptee
        | C::PlafondAffaibli
        | C::TitreDejaOuvert
        | C::OrganeInadmis => StatusCode::UNPROCESSABLE_ENTITY,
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
    a.jetons
        .verifier(jeton)
        .await
        .map_err(|r| r.code().map_or_else(panne, refus))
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
    // Aiguillage sur le type fermé (story L.3) : une commande qu'un autre module prend ne passe
    // jamais par l'associé.
    if let Some(m) = a.modules.iter().find(|m| m.prend(commande.type_message)) {
        return match m.executer(commande, emetteur, a.horloge.now(), trace).await {
            Ok(accuse) => HttpResponse::Accepted().json(accuse),
            Err(code) => code.map_or_else(panne, refus),
        };
    }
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

/// Une demande de déploiement, une entité ou une décision inconnue : 404 `objet_inconnu` (le
/// contrat ne déclare que 401 et 404 pour ces routes).
fn objet_inconnu() -> HttpResponse {
    HttpResponse::NotFound().json(contrat::Refus {
        code: CodeRefus::ObjetInconnu,
    })
}

/// `GET /v1/deploiements/{demande_id}` : même vérification de jeton que les autres lectures ; un
/// identifiant hors forme est une demande inconnue.
async fn lire_deploiement(
    a: web::Data<Assemblage>,
    req: HttpRequest,
    chemin: web::Path<String>,
) -> HttpResponse {
    if let Err(r) = authentifier(&a, &req).await {
        return r;
    }
    let Ok(id) = Uuid::parse_str(&chemin.into_inner()) else {
        return objet_inconnu();
    };
    let Some(lecture) = a.deploiements.as_ref() else {
        return objet_inconnu();
    };
    match lecture.demande(id).await {
        Ok(Some(d)) => HttpResponse::Ok().json(d),
        Ok(None) => objet_inconnu(),
        Err(LectureIndisponible) => panne(),
    }
}

/// `GET /v1/entites/{entite_id}` et `GET /v1/entites/{entite_id}/decisions/{decision_id}` : même
/// vérification de jeton que les autres lectures, puis 404 `objet_inconnu`, l'identifiant fût-il
/// hors forme. Aucune entité n'existe avant le cas d'usage ; la story E5.1 branche ici la vue.
async fn lire_entite(a: web::Data<Assemblage>, req: HttpRequest) -> HttpResponse {
    match authentifier(&a, &req).await {
        Ok(_) => objet_inconnu(),
        Err(r) => r,
    }
}

/// Corps de `POST /v1/revocations` (formulaire) ; tout autre champ est une faute de forme.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FormRevocation {
    logout_token: String,
}

/// Un refus de `POST /v1/revocations`, dont le contrat ne déclare que 400
/// `[à confirmer, attente-associe B-10]`.
fn refus_revocation(code: CodeRefus) -> HttpResponse {
    HttpResponse::BadRequest().json(contrat::Refus { code })
}

/// `POST /v1/revocations` : sans jeton porteur (contrat, `security: []`) ; le `logout_token` est
/// vérifié par le port [`Revocations`].
async fn revoquer(
    a: web::Data<Assemblage>,
    corps: Result<web::Form<FormRevocation>, actix_web::Error>,
) -> HttpResponse {
    let Ok(corps) = corps else {
        return refus_revocation(CodeRefus::SchemaInvalide);
    };
    let jeton = corps.into_inner().logout_token;
    if jeton.is_empty() || jeton.len() > BORNE_JETON {
        return refus_revocation(CodeRefus::SchemaInvalide);
    }
    match a.revocations.inscrire(&jeton).await {
        Ok(()) => HttpResponse::Ok().finish(),
        Err(r) => r.code().map_or_else(panne, refus_revocation),
    }
}

/// Schéma fermé d'une commande, embarqué à la compilation (aucun fichier lu à la requête).
const SCHEMA_COMMANDE: &str = include_str!("../../../../docs/contrat/schemas/Commande.1.json");

/// Schéma fermé d'un fait, embarqué à la compilation.
const SCHEMA_FAIT: &str = include_str!("../../../../docs/contrat/schemas/Fait.1.json");

/// Le schéma d'un type de message à une version : `Commande.1.json` pour les cinq commandes,
/// `Fait.1.json` pour les cinq événements `[à confirmer, attente-associe B-10]`. Seuls ces deux
/// textes embarqués peuvent être rendus : la requête ne désigne jamais un fichier.
fn schema_de(type_message: &str, version: &str) -> Option<&'static str> {
    let t: contrat::TypeMessage =
        serde_json::from_value(serde_json::Value::from(type_message)).ok()?;
    if version.parse::<u64>().ok()? != contrat::vocabulaires::VERSION_COURANTE.get() {
        return None;
    }
    let vocabulaire: kongruenz_kernel::enveloppe::Vocabulaire = t.vocabulaire().into();
    Some(if vocabulaire.est_commande() {
        SCHEMA_COMMANDE
    } else {
        SCHEMA_FAIT
    })
}

/// `GET /v1/schemas/{type}/{version}` : sans jeton (contrat, `security: []`). Un type ou une
/// version inconnus : 404 `type_inconnu` (le contrat ne déclare que 404 pour cette route).
async fn lire_schema(chemin: web::Path<(String, String)>) -> HttpResponse {
    let (type_message, version) = chemin.into_inner();
    schema_de(&type_message, &version).map_or_else(
        || {
            HttpResponse::NotFound().json(contrat::Refus {
                code: CodeRefus::TypeInconnu,
            })
        },
        |schema| {
            HttpResponse::Ok()
                .content_type("application/schema+json")
                .body(schema)
        },
    )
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
        .service(
            web::resource("/v1/deploiements/{demande_id}").route(web::get().to(lire_deploiement)),
        )
        .service(web::resource("/v1/entites/{entite_id}").route(web::get().to(lire_entite)))
        .service(
            web::resource("/v1/entites/{entite_id}/decisions/{decision_id}")
                .route(web::get().to(lire_entite)),
        )
        .service(web::resource("/sante").route(web::get().to(sante)))
        .service(web::resource("/pret").route(web::get().to(pret)))
        .service(web::resource("/v1/revocations").route(web::post().to(revoquer)))
        .service(web::resource("/v1/schemas/{type}/{version}").route(web::get().to(lire_schema)));
}

/// Lance le serveur sur `adresse` jusqu'à son arrêt (le binaire de la tranche l'appelle).
///
/// # Errors
/// L'adresse ne peut être écoutée.
pub fn servir(assemblage: Assemblage, adresse: &str) -> std::io::Result<()> {
    actix_web::rt::System::new().block_on(servir_sur(assemblage, adresse))
}

/// Sert `assemblage` sur `adresse` jusqu'à l'arrêt, dans le système actix déjà lancé (le binaire
/// y prépare d'abord ses adaptateurs réels, story 4.5b).
///
/// # Errors
/// L'adresse ne peut être écoutée.
pub async fn servir_sur(assemblage: Assemblage, adresse: &str) -> std::io::Result<()> {
    let donnees = web::Data::new(assemblage);
    actix_web::HttpServer::new(move || {
        let d = donnees.clone();
        actix_web::App::new().configure(move |cfg| configurer(cfg, d))
    })
    .bind(adresse)?
    .run()
    .await
}
