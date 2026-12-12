//! Vérificateur de jetons Keycloak (story 1.8 ; FR-006, ADR-012, `DoD` 2).
//!
//! Adaptateur du port [`VerificateurJeton`] du noyau. Il vérifie lui-même un jeton d'accès :
//!
//! - **algorithme** épinglé à RS256 (`alg: none`, HS256 et tout autre algorithme refusés avant
//!   même de chercher la clé) ; clé du JWKS du royaume de type RSA, d'usage signature ;
//! - **`kid`** connu, sinon **un seul** rafraîchissement du JWKS, et au plus un par
//!   [`Configuration::intervalle_rafraichissement`] (un flot de `kid` inconnus ne fait pas
//!   tomber Keycloak) ;
//! - **`iss`** (le royaume) et **`aud`** comparés exactement ;
//! - **`exp`** obligatoire et **`nbf`** facultatif, lus contre l'[`Clock`] injectée avec une
//!   tolérance explicite ([`Configuration::tolerance`]) : à la borne exacte, le jeton est expiré ;
//! - **`jti`**, **`sub`**, nature d'acteur, rôle, portées et niveau obligatoires et de forme
//!   fermée.
//!
//! Les noms des claims de nature, de rôle, de portées et de niveau sont une hypothèse
//! ([`NomsDeClaims`], ADR-012 § 5, architecture § 3) `[hypothèse à valider : configuration du
//! royaume versionnée]`. Un refus ne porte jamais le jeton ni ses claims ([`ErreurJeton`] est une
//! énumération sans données) ; le JWKS indisponible n'est pas un refus mais
//! [`ErreurJeton::Indisponible`].

use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use async_trait::async_trait;
use chrono::DateTime;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use kongruenz_kernel::enveloppe::{ActeurId, JetonId, NatureActeur, Role};
use kongruenz_kernel::habilitation::{
    ErreurJeton, Habilitation, JetonVerifie, Niveau, Portee, VerificateurJeton,
};
use kongruenz_kernel::time::{Clock, OccurredAt};
use serde::Deserialize;
use serde_json::{Map, Value};
use thiserror::Error;

#[cfg(test)]
mod essais;

/// Une clé du JWKS (RFC 7517), réduite à ce que la vérification RS256 lit. Données publiques.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Jwk {
    pub kty: String,
    #[serde(default)]
    pub kid: Option<String>,
    #[serde(default, rename = "use")]
    pub usage: Option<String>,
    #[serde(default)]
    pub alg: Option<String>,
    #[serde(default)]
    pub n: Option<String>,
    #[serde(default)]
    pub e: Option<String>,
}

/// Le jeu de clés publiques du royaume.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Jwks {
    pub keys: Vec<Jwk>,
}

/// Le JWKS n'a pas pu être lu (réseau, statut, forme).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("JWKS indisponible")]
pub struct JwksIndisponible;

/// D'où viennent les clés publiques : Keycloak par HTTP, ou un faux dans les tests.
#[async_trait]
pub trait SourceJwks: Send + Sync {
    /// Lit le JWKS courant.
    ///
    /// # Errors
    /// [`JwksIndisponible`] si la source ne répond pas ou répond hors forme.
    async fn charger(&self) -> Result<Jwks, JwksIndisponible>;
}

/// Le point `…/protocol/openid-connect/certs` du royaume.
#[derive(Debug, Clone)]
pub struct JwksHttp {
    client: reqwest::Client,
    url: String,
}

impl JwksHttp {
    /// Délai maximal d'une lecture du JWKS.
    pub const DELAI: Duration = Duration::from_secs(5);

    /// # Errors
    /// [`JwksIndisponible`] si le client HTTP ne peut pas être construit.
    pub fn new(url: impl Into<String>) -> Result<Self, JwksIndisponible> {
        let client = reqwest::Client::builder()
            .timeout(Self::DELAI)
            .build()
            .map_err(|_| JwksIndisponible)?;
        Ok(Self {
            client,
            url: url.into(),
        })
    }
}

#[async_trait]
impl SourceJwks for JwksHttp {
    async fn charger(&self) -> Result<Jwks, JwksIndisponible> {
        let reponse = self
            .client
            .get(&self.url)
            .send()
            .await
            .map_err(|_| JwksIndisponible)?;
        if !reponse.status().is_success() {
            return Err(JwksIndisponible);
        }
        let corps = reponse.bytes().await.map_err(|_| JwksIndisponible)?;
        serde_json::from_slice(&corps).map_err(|_| JwksIndisponible)
    }
}

/// Noms des claims propres à la tranche `[hypothèse à valider, ADR-012 § 5]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NomsDeClaims {
    /// Portées, séparées par des espaces (défaut `scope`).
    pub portees: String,
    /// Niveau d'assurance, entier ou entier en texte (défaut `acr`).
    pub niveau: String,
    /// Nature d'acteur : `personne`, `agent` ou `service` (défaut `kz_nature`, attribut de client).
    pub nature: String,
    /// Rôle (défaut `kz_role`).
    pub role: String,
}

impl Default for NomsDeClaims {
    fn default() -> Self {
        Self {
            portees: "scope".to_owned(),
            niveau: "acr".to_owned(),
            nature: "kz_nature".to_owned(),
            role: "kz_role".to_owned(),
        }
    }
}

/// Ce que le vérificateur attend du royaume.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Configuration {
    /// `iss` attendu : l'URL du royaume telle que Keycloak l'écrit.
    pub emetteur: String,
    /// Valeur que `aud` doit contenir.
    pub audience: String,
    /// Décalage d'horloge toléré sur `exp` et `nbf` `[à confirmer : valeur d'exploitation]`.
    pub tolerance: Duration,
    /// Écart minimal entre deux lectures du JWKS.
    pub intervalle_rafraichissement: Duration,
    pub claims: NomsDeClaims,
}

impl Configuration {
    /// Tolérance de 30 s et un rafraîchissement au plus toutes les 10 s `[à confirmer]`.
    #[must_use]
    pub fn new(emetteur: impl Into<String>, audience: impl Into<String>) -> Self {
        Self {
            emetteur: emetteur.into(),
            audience: audience.into(),
            tolerance: Duration::from_secs(30),
            intervalle_rafraichissement: Duration::from_secs(10),
            claims: NomsDeClaims::default(),
        }
    }
}

#[derive(Default)]
struct Cache {
    cles: HashMap<String, DecodingKey>,
    dernier: Option<OccurredAt>,
}

/// Adaptateur Keycloak du port [`VerificateurJeton`].
pub struct VerificateurKeycloak {
    source: Arc<dyn SourceJwks>,
    horloge: Arc<dyn Clock>,
    config: Configuration,
    cache: RwLock<Cache>,
}

impl std::fmt::Debug for VerificateurKeycloak {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let n = self
            .cache
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .cles
            .len();
        f.debug_struct("VerificateurKeycloak")
            .field("emetteur", &self.config.emetteur)
            .field("audience", &self.config.audience)
            .field("cles", &n)
            .finish_non_exhaustive()
    }
}

/// Les clés RS256 de signature d'un JWKS, par `kid`. Les autres sont ignorées.
fn cles_rs256(jwks: &Jwks) -> HashMap<String, DecodingKey> {
    jwks.keys
        .iter()
        .filter(|k| k.kty == "RSA")
        .filter(|k| k.usage.as_deref().is_none_or(|u| u == "sig"))
        .filter(|k| k.alg.as_deref().is_none_or(|a| a == "RS256"))
        .filter_map(|k| {
            let (kid, n, e) = (k.kid.as_ref()?, k.n.as_ref()?, k.e.as_ref()?);
            let cle = DecodingKey::from_rsa_components(n, e).ok()?;
            Some((kid.clone(), cle))
        })
        .collect()
}

fn texte<'a>(claims: &'a Map<String, Value>, nom: &str) -> Option<&'a str> {
    claims.get(nom).and_then(Value::as_str)
}

fn secondes(d: Duration) -> i64 {
    i64::try_from(d.as_secs()).unwrap_or(i64::MAX)
}

fn audience_contient(aud: Option<&Value>, attendue: &str) -> bool {
    match aud {
        Some(Value::String(a)) => a == attendue,
        Some(Value::Array(v)) => v.iter().any(|a| a.as_str() == Some(attendue)),
        _ => false,
    }
}

fn niveau(v: Option<&Value>) -> Option<Niveau> {
    match v? {
        Value::String(s) => s.parse().ok().map(Niveau),
        Value::Number(n) => n.as_u64().and_then(|x| u8::try_from(x).ok()).map(Niveau),
        _ => None,
    }
}

fn nature(s: &str) -> Option<NatureActeur> {
    match s {
        "personne" => Some(NatureActeur::Personne),
        "agent" => Some(NatureActeur::Agent),
        "service" => Some(NatureActeur::Service),
        _ => None,
    }
}

impl VerificateurKeycloak {
    #[must_use]
    pub fn new(
        source: Arc<dyn SourceJwks>,
        horloge: Arc<dyn Clock>,
        config: Configuration,
    ) -> Self {
        Self {
            source,
            horloge,
            config,
            cache: RwLock::new(Cache::default()),
        }
    }

    fn cle(&self, kid: &str) -> Option<DecodingKey> {
        self.cache
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .cles
            .get(kid)
            .cloned()
    }

    /// Relit le JWKS, sauf si la dernière lecture réussie date de moins de l'intervalle.
    async fn rafraichir(&self) -> Result<(), ErreurJeton> {
        let maintenant = self.horloge.now().0;
        let intervalle = chrono::Duration::from_std(self.config.intervalle_rafraichissement)
            .unwrap_or(chrono::Duration::MAX);
        let dernier = self
            .cache
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .dernier;
        if let Some(d) = dernier
            && maintenant < d.0 + intervalle
        {
            return Ok(());
        }
        let jwks = self
            .source
            .charger()
            .await
            .map_err(|_| ErreurJeton::Indisponible)?;
        let mut cache = self.cache.write().unwrap_or_else(PoisonError::into_inner);
        cache.cles = cles_rs256(&jwks);
        cache.dernier = Some(OccurredAt(maintenant));
        drop(cache);
        Ok(())
    }

    async fn cle_pour(&self, kid: &str) -> Result<DecodingKey, ErreurJeton> {
        if let Some(cle) = self.cle(kid) {
            return Ok(cle);
        }
        self.rafraichir().await?;
        self.cle(kid).ok_or(ErreurJeton::Invalide)
    }

    /// Fenêtre de validité, puis droits. Les claims ont déjà passé la signature.
    fn lire(&self, claims: &Map<String, Value>) -> Result<JetonVerifie, ErreurJeton> {
        use ErreurJeton::{Expire, Invalide};
        if texte(claims, "iss") != Some(self.config.emetteur.as_str()) {
            return Err(Invalide);
        }
        if !audience_contient(claims.get("aud"), &self.config.audience) {
            return Err(Invalide);
        }
        let maintenant = self.horloge.now().0.timestamp();
        let tolerance = secondes(self.config.tolerance);
        let exp = claims.get("exp").and_then(Value::as_i64).ok_or(Invalide)?;
        let limite = exp.saturating_add(tolerance);
        if maintenant >= limite {
            return Err(Expire);
        }
        if let Some(nbf) = claims.get("nbf") {
            let nbf = nbf.as_i64().ok_or(Invalide)?;
            if maintenant.saturating_add(tolerance) < nbf {
                return Err(Expire);
            }
        }
        let noms = &self.config.claims;
        let jti = texte(claims, "jti").ok_or(Invalide)?;
        let sujet = texte(claims, "sub").ok_or(Invalide)?;
        let portees = texte(claims, &noms.portees)
            .unwrap_or_default()
            .split_whitespace()
            .map(Portee::try_from)
            .collect::<Result<BTreeSet<_>, _>>()
            .map_err(|_| Invalide)?;
        let habilitation = Habilitation {
            sujet: ActeurId::try_from(sujet).map_err(|_| Invalide)?,
            nature_acteur: texte(claims, &noms.nature)
                .and_then(nature)
                .ok_or(Invalide)?,
            role: Role::try_from(texte(claims, &noms.role).ok_or(Invalide)?)
                .map_err(|_| Invalide)?,
            portees,
            niveau: niveau(claims.get(&noms.niveau)).ok_or(Invalide)?,
            expire_le: OccurredAt(DateTime::from_timestamp(exp, 0).ok_or(Invalide)?),
        };
        Ok(JetonVerifie {
            jti: JetonId::try_from(jti).map_err(|_| Invalide)?,
            habilitation,
        })
    }
}

#[async_trait]
impl VerificateurJeton for VerificateurKeycloak {
    async fn verifier(&self, jeton_brut: &str) -> Result<JetonVerifie, ErreurJeton> {
        let entete = jsonwebtoken::decode_header(jeton_brut).map_err(|_| ErreurJeton::Invalide)?;
        if entete.alg != Algorithm::RS256 {
            return Err(ErreurJeton::Invalide);
        }
        let kid = entete.kid.ok_or(ErreurJeton::Invalide)?;
        let cle = self.cle_pour(&kid).await?;
        // Signature et algorithme seulement : le temps, `iss` et `aud` sont lus par `lire`,
        // contre l'horloge injectée.
        let mut validation = Validation::new(Algorithm::RS256);
        validation.required_spec_claims.clear();
        validation.validate_exp = false;
        validation.validate_nbf = false;
        validation.validate_aud = false;
        validation.leeway = 0;
        let donnees = jsonwebtoken::decode::<Map<String, Value>>(jeton_brut, &cle, &validation)
            .map_err(|_| ErreurJeton::Invalide)?;
        self.lire(&donnees.claims)
    }
}
