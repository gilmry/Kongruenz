//! Essais du vérificateur sans Keycloak : clés RSA de test tirées au lancement par la commande
//! `openssl` (jamais écrites dans le dépôt), JWKS servi par une source fausse qui compte ses
//! lectures, horloge réglable.

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kongruenz_kernel::enveloppe::{NatureActeur, SessionId};
use kongruenz_kernel::habilitation::{ErreurJeton, Niveau, VerificateurJeton};
use kongruenz_kernel::revocation::VerificateurDeconnexion;
use kongruenz_kernel::time::{Clock, OccurredAt};
use serde_json::{Value, json};

use crate::{
    Configuration, EVENEMENT_DECONNEXION, Jwk, Jwks, JwksIndisponible, SourceJwks, TYP_DECONNEXION,
    VerificateurKeycloak,
};

const EMETTEUR: &str = "http://127.0.0.1:1/realms/kz-essai";
const AUDIENCE: &str = "kongruenz";
const CLIENT_CONNEXION: &str = "kz-essai";
const T0: i64 = 1_800_000_000;
const TOL: i64 = 30;

struct CleEssai {
    der: Vec<u8>,
    n: String,
}

fn openssl(args: &[&str], dossier: &Path) -> Vec<u8> {
    let sortie = Command::new("openssl")
        .args(args)
        .current_dir(dossier)
        .stderr(Stdio::null())
        .output()
        .unwrap();
    assert!(sortie.status.success(), "openssl {args:?}");
    sortie.stdout
}

fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn generer() -> CleEssai {
    let dossier = std::env::temp_dir().join(format!("kz-kc-{}", uuid::Uuid::now_v7()));
    std::fs::create_dir(&dossier).unwrap();
    openssl(
        &["genrsa", "-traditional", "-out", "k.pem", "2048"],
        &dossier,
    );
    openssl(
        &[
            "rsa",
            "-in",
            "k.pem",
            "-outform",
            "DER",
            "-traditional",
            "-out",
            "k.der",
        ],
        &dossier,
    );
    let modulus = String::from_utf8(openssl(
        &["rsa", "-in", "k.pem", "-noout", "-modulus"],
        &dossier,
    ))
    .unwrap();
    let der = std::fs::read(dossier.join("k.der")).unwrap();
    std::fs::remove_dir_all(&dossier).unwrap();
    let modulus = modulus.trim().trim_start_matches("Modulus=");
    CleEssai {
        der,
        n: URL_SAFE_NO_PAD.encode(hex(modulus)),
    }
}

/// Deux clés : `a` publiée par le royaume, `b` jamais publiée (sauf rotation).
static CLES: LazyLock<(CleEssai, CleEssai)> = LazyLock::new(|| (generer(), generer()));

fn jwk(kid: &str, cle: &CleEssai) -> Jwk {
    Jwk {
        kty: "RSA".to_owned(),
        kid: Some(kid.to_owned()),
        usage: Some("sig".to_owned()),
        alg: Some("RS256".to_owned()),
        n: Some(cle.n.clone()),
        e: Some("AQAB".to_owned()),
    }
}

#[derive(Default)]
struct SourceFausse {
    jwks: Mutex<Jwks>,
    lectures: AtomicUsize,
    panne: AtomicBool,
}

impl SourceFausse {
    fn publier(&self, cles: Vec<Jwk>) {
        *self.jwks.lock().unwrap_or_else(PoisonError::into_inner) = Jwks { keys: cles };
    }
    fn lectures(&self) -> usize {
        self.lectures.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl SourceJwks for SourceFausse {
    async fn charger(&self) -> Result<Jwks, JwksIndisponible> {
        self.lectures.fetch_add(1, Ordering::SeqCst);
        if self.panne.load(Ordering::SeqCst) {
            return Err(JwksIndisponible);
        }
        Ok(self
            .jwks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone())
    }
}

struct HorlogeReglable(AtomicI64);

impl HorlogeReglable {
    fn regler(&self, t: i64) {
        self.0.store(t, Ordering::SeqCst);
    }
}

impl Clock for HorlogeReglable {
    fn now(&self) -> OccurredAt {
        let t = self.0.load(Ordering::SeqCst);
        OccurredAt(DateTime::<Utc>::from_timestamp(t, 0).unwrap())
    }
}

struct Banc {
    source: Arc<SourceFausse>,
    horloge: Arc<HorlogeReglable>,
    verificateur: VerificateurKeycloak,
}

fn banc() -> Banc {
    let source = Arc::new(SourceFausse::default());
    source.publier(vec![jwk("a", &CLES.0)]);
    let horloge = Arc::new(HorlogeReglable(AtomicI64::new(T0)));
    let mut config = Configuration::new(EMETTEUR, AUDIENCE);
    config.tolerance = Duration::from_secs(30);
    config.intervalle_rafraichissement = Duration::from_secs(10);
    config.audiences_deconnexion = vec![CLIENT_CONNEXION.to_owned()];
    let verificateur = VerificateurKeycloak::new(source.clone(), horloge.clone(), config);
    Banc {
        source,
        horloge,
        verificateur,
    }
}

fn claims() -> Value {
    json!({
        "iss": EMETTEUR,
        "aud": ["account", AUDIENCE],
        "exp": T0 + 300,
        "nbf": T0 - 5,
        "iat": T0 - 5,
        "jti": "onrtro:jti-fictif-1",
        "sub": "0b7e5f0a-sujet-fictif",
        "sid": "5d3c9e2a-sid-fictif",
        "scope": "openid associe.rfc.consentir",
        "acr": "1",
        "kz_nature": "personne",
        "kz_role": "associe",
    })
}

fn avec(modif: &[(&str, Value)]) -> Value {
    let mut c = claims();
    for (k, v) in modif {
        if v.is_null() {
            c.as_object_mut().unwrap().remove(*k);
        } else {
            c[*k] = v.clone();
        }
    }
    c
}

fn signer(kid: &str, cle: &CleEssai, claims: &Value) -> String {
    signer_typ(kid, cle, Some("JWT"), claims)
}

fn signer_typ(kid: &str, cle: &CleEssai, typ: Option<&str>, claims: &Value) -> String {
    let mut entete = Header::new(Algorithm::RS256);
    entete.kid = Some(kid.to_owned());
    entete.typ = typ.map(str::to_owned);
    jsonwebtoken::encode(&entete, claims, &EncodingKey::from_rsa_der(&cle.der)).unwrap()
}

fn b64(v: &Value) -> String {
    URL_SAFE_NO_PAD.encode(serde_json::to_vec(v).unwrap())
}

#[tokio::test]
async fn jeton_valide_donne_l_habilitation() {
    let b = banc();
    let v = b
        .verificateur
        .verifier(&signer("a", &CLES.0, &claims()))
        .await
        .unwrap();
    assert_eq!(v.jti.as_str(), "onrtro:jti-fictif-1");
    let h = v.habilitation;
    assert_eq!(h.sujet.as_str(), "0b7e5f0a-sujet-fictif");
    assert_eq!(h.nature_acteur, NatureActeur::Personne);
    assert_eq!(h.role.as_str(), "associe");
    let portees: Vec<_> = h.portees.iter().map(|p| p.as_str().to_owned()).collect();
    assert_eq!(portees, ["associe.rfc.consentir", "openid"]);
    assert_eq!(h.niveau, Niveau(1));
    assert_eq!(h.expire_le.0.timestamp(), T0 + 300);
    assert_eq!(h.emis_le.0.timestamp(), T0 - 5);
    assert_eq!(
        h.session.as_ref().map(SessionId::as_str),
        Some("5d3c9e2a-sid-fictif")
    );
    let sans_sid = b
        .verificateur
        .verifier(&signer("a", &CLES.0, &avec(&[("sid", Value::Null)])))
        .await
        .unwrap();
    assert_eq!(sans_sid.habilitation.session, None);
    let agent = avec(&[("kz_nature", json!("agent")), ("acr", json!(2))]);
    let v = b
        .verificateur
        .verifier(&signer("a", &CLES.0, &agent))
        .await
        .unwrap();
    assert_eq!(v.habilitation.nature_acteur, NatureActeur::Agent);
    assert_eq!(v.habilitation.niveau, Niveau(2));
}

#[tokio::test]
async fn refus_types() {
    let b = banc();
    let a = |c: &Value| signer("a", &CLES.0, c);
    let cas: Vec<(&str, String, ErreurJeton)> = vec![
        ("absent", String::new(), ErreurJeton::Invalide),
        (
            "hors forme",
            "pas.un.jeton".to_owned(),
            ErreurJeton::Invalide,
        ),
        (
            "expiré",
            a(&avec(&[("exp", json!(T0 - 600))])),
            ErreurJeton::Expire,
        ),
        (
            "mal signé",
            signer("a", &CLES.1, &claims()),
            ErreurJeton::Invalide,
        ),
        (
            "mauvais aud",
            a(&avec(&[("aud", json!("autre"))])),
            ErreurJeton::Invalide,
        ),
        (
            "aud absent",
            a(&avec(&[("aud", Value::Null)])),
            ErreurJeton::Invalide,
        ),
        (
            "exp absent",
            a(&avec(&[("exp", Value::Null)])),
            ErreurJeton::Invalide,
        ),
        (
            "jti absent",
            a(&avec(&[("jti", Value::Null)])),
            ErreurJeton::Invalide,
        ),
        (
            "sub hors forme",
            a(&avec(&[("sub", json!("a b"))])),
            ErreurJeton::Invalide,
        ),
        (
            "nature inconnue",
            a(&avec(&[("kz_nature", json!("robot"))])),
            ErreurJeton::Invalide,
        ),
        (
            "rôle absent",
            a(&avec(&[("kz_role", Value::Null)])),
            ErreurJeton::Invalide,
        ),
        (
            "portée hors forme",
            a(&avec(&[("scope", json!("Associe.RFC"))])),
            ErreurJeton::Invalide,
        ),
        (
            "niveau absent",
            a(&avec(&[("acr", Value::Null)])),
            ErreurJeton::Invalide,
        ),
        (
            "niveau hors forme",
            a(&avec(&[("acr", json!("fort"))])),
            ErreurJeton::Invalide,
        ),
        (
            "iat absent",
            a(&avec(&[("iat", Value::Null)])),
            ErreurJeton::Invalide,
        ),
        (
            "sid hors forme",
            a(&avec(&[("sid", json!("a b"))])),
            ErreurJeton::Invalide,
        ),
        (
            "typ de déconnexion",
            signer_typ("a", &CLES.0, Some(TYP_DECONNEXION), &claims()),
            ErreurJeton::Invalide,
        ),
    ];
    for (nom, jeton, attendu) in cas {
        assert_eq!(
            (nom, b.verificateur.verifier(&jeton).await),
            (nom, Err(attendu))
        );
    }
}

#[tokio::test]
async fn borne_de_tolerance() {
    let b = banc();
    let jeton = |c: &Value| signer("a", &CLES.0, c);
    // exp + tolérance = maintenant : expiré ; une seconde de plus : accepté.
    let borne = jeton(&avec(&[("exp", json!(T0 - TOL))]));
    assert_eq!(
        b.verificateur.verifier(&borne).await,
        Err(ErreurJeton::Expire)
    );
    let juste = jeton(&avec(&[("exp", json!(T0 - TOL + 1))]));
    assert!(b.verificateur.verifier(&juste).await.is_ok());
    // nbf = maintenant + tolérance : accepté ; une seconde plus tard : pas encore valide.
    let nbf = jeton(&avec(&[("nbf", json!(T0 + TOL))]));
    assert!(b.verificateur.verifier(&nbf).await.is_ok());
    let tot = jeton(&avec(&[("nbf", json!(T0 + TOL + 1))]));
    assert_eq!(
        b.verificateur.verifier(&tot).await,
        Err(ErreurJeton::Expire)
    );
    // Le même jeton expire quand l'horloge avance.
    let valide = jeton(&claims());
    b.horloge.regler(T0 + 300 + TOL);
    assert_eq!(
        b.verificateur.verifier(&valide).await,
        Err(ErreurJeton::Expire)
    );
}

#[tokio::test]
async fn kid_inconnu_un_seul_rafraichissement() {
    let b = banc();
    let valide = signer("a", &CLES.0, &claims());
    let inconnu = signer("b", &CLES.1, &claims());
    assert!(b.verificateur.verifier(&valide).await.is_ok());
    assert_eq!(b.source.lectures(), 1, "première lecture");
    assert!(b.verificateur.verifier(&valide).await.is_ok());
    assert_eq!(b.source.lectures(), 1, "clé en cache");
    // Dans l'intervalle : un kid inconnu ne relit pas le JWKS.
    for _ in 0..5 {
        assert_eq!(
            b.verificateur.verifier(&inconnu).await,
            Err(ErreurJeton::Invalide)
        );
    }
    assert_eq!(b.source.lectures(), 1, "intervalle");
    // Hors de l'intervalle : une seule relecture par vérification.
    b.horloge.regler(T0 + 10);
    assert_eq!(
        b.verificateur.verifier(&inconnu).await,
        Err(ErreurJeton::Invalide)
    );
    assert_eq!(b.source.lectures(), 2, "une relecture");
    // Rotation : la clé b est publiée, elle est trouvée à la relecture suivante.
    b.source.publier(vec![jwk("a", &CLES.0), jwk("b", &CLES.1)]);
    b.horloge.regler(T0 + 20);
    assert!(b.verificateur.verifier(&inconnu).await.is_ok());
    assert_eq!(b.source.lectures(), 3, "rotation");
}

#[tokio::test]
async fn jwks_indisponible_n_est_pas_un_refus() {
    let b = banc();
    b.source.panne.store(true, Ordering::SeqCst);
    let valide = signer("a", &CLES.0, &claims());
    assert_eq!(
        b.verificateur.verifier(&valide).await,
        Err(ErreurJeton::Indisponible)
    );
    // Une panne ne bloque pas la relecture suivante.
    b.source.panne.store(false, Ordering::SeqCst);
    assert!(b.verificateur.verifier(&valide).await.is_ok());
    assert_eq!(b.source.lectures(), 2);
}

#[tokio::test]
async fn algorithmes_refuses_et_autre_royaume() {
    let b = banc();
    let c = claims();
    // alg: none, sans signature.
    let none = format!(
        "{}.{}.",
        b64(&json!({"alg": "none", "typ": "JWT", "kid": "a"})),
        b64(&c)
    );
    // Confusion RS256/HS256 : HMAC dont le secret est la clé publique publiée.
    let mut hs = Header::new(Algorithm::HS256);
    hs.kid = Some("a".to_owned());
    let secret = URL_SAFE_NO_PAD.decode(&CLES.0.n).unwrap();
    let confusion = jsonwebtoken::encode(&hs, &c, &EncodingKey::from_secret(&secret)).unwrap();
    let jwk_json = serde_json::to_vec(&json!({"kty": "RSA", "n": CLES.0.n, "e": "AQAB"})).unwrap();
    let confusion_jwk =
        jsonwebtoken::encode(&hs, &c, &EncodingKey::from_secret(&jwk_json)).unwrap();
    // Autre royaume : bien signé, autre émetteur.
    let autre = signer(
        "a",
        &CLES.0,
        &avec(&[("iss", json!("http://127.0.0.1:1/realms/autre"))]),
    );
    // Sans kid.
    let sans_kid = jsonwebtoken::encode(
        &Header::new(Algorithm::RS256),
        &c,
        &EncodingKey::from_rsa_der(&CLES.0.der),
    )
    .unwrap();
    for (nom, jeton) in [
        ("none", none),
        ("hs256", confusion),
        ("hs256 jwk", confusion_jwk),
        ("autre royaume", autre),
        ("sans kid", sans_kid),
    ] {
        assert_eq!(
            (nom, b.verificateur.verifier(&jeton).await),
            (nom, Err(ErreurJeton::Invalide))
        );
    }
}

#[tokio::test]
async fn jwks_filtre_les_cles() {
    let b = banc();
    let mut chiffrement = jwk("a", &CLES.0);
    chiffrement.usage = Some("enc".to_owned());
    let mut autre_alg = jwk("a", &CLES.0);
    autre_alg.alg = Some("RS512".to_owned());
    let mut ec = jwk("a", &CLES.0);
    ec.kty = "EC".to_owned();
    let valide = signer("a", &CLES.0, &claims());
    for (i, cle) in [chiffrement, autre_alg, ec].into_iter().enumerate() {
        b.source.publier(vec![cle]);
        b.horloge.regler(T0 + 100 * i64::try_from(i).unwrap());
        assert_eq!(
            (i, b.verificateur.verifier(&valide).await),
            (i, Err(ErreurJeton::Invalide))
        );
    }
}

#[tokio::test]
async fn rien_du_jeton_dans_les_traces() {
    let b = banc();
    let jeton = signer("a", &CLES.0, &claims());
    let _ = b.verificateur.verifier(&jeton).await;
    let mal = signer("a", &CLES.1, &claims());
    let refus = b.verificateur.verifier(&mal).await.unwrap_err();
    let traces = format!("{refus} {refus:?} {:?}", b.verificateur);
    let signature = jeton.rsplit('.').next().unwrap();
    assert!(!traces.contains(signature));
    assert!(!traces.contains("jti-fictif"));
    assert!(!traces.contains(&CLES.0.n[..16]));
}

// --- Déconnexion back-channel (story 1.10) -------------------------------------------------

/// Un `logout_token` tel que Keycloak 26.8.2 l'émet (relevé du 2026-12-12, valeurs fictives).
fn deconnexion() -> Value {
    json!({
        "iss": EMETTEUR,
        "aud": CLIENT_CONNEXION,
        "iat": T0 - 1,
        "exp": T0 - 1 + 120,
        "jti": "4b8a7c1e-0d2f-4e6a-9b3c-jti-fictif",
        "sub": "0b7e5f0a-sujet-fictif",
        "sid": "5d3c9e2a-sid-fictif",
        "typ": "Logout",
        "events": { EVENEMENT_DECONNEXION: {} },
    })
}

fn deconnexion_avec(modif: &[(&str, Value)]) -> Value {
    let mut c = deconnexion();
    for (k, v) in modif {
        if v.is_null() {
            c.as_object_mut().unwrap().remove(*k);
        } else {
            c[*k] = v.clone();
        }
    }
    c
}

fn signer_deconnexion(c: &Value) -> String {
    signer_typ("a", &CLES.0, Some(TYP_DECONNEXION), c)
}

// @happy — un `logout_token` de Keycloak donne sa session, son sujet et son émission ; sujet
// seul ou session seule sont acceptés ; `aud` en tableau aussi.
#[tokio::test]
async fn deconnexion_valide() {
    let b = banc();
    let v = &b.verificateur;
    let d = v
        .verifier_deconnexion(&signer_deconnexion(&deconnexion()))
        .await
        .unwrap();
    assert_eq!(
        d.sujet().map(kongruenz_kernel::enveloppe::ActeurId::as_str),
        Some("0b7e5f0a-sujet-fictif")
    );
    assert_eq!(
        d.session().map(SessionId::as_str),
        Some("5d3c9e2a-sid-fictif")
    );
    assert_eq!(d.avant().0.timestamp(), T0 - 1);
    let sujet_seul = signer_deconnexion(&deconnexion_avec(&[("sid", Value::Null)]));
    let d = v.verifier_deconnexion(&sujet_seul).await.unwrap();
    assert_eq!(d.session(), None);
    let session_seule = signer_deconnexion(&deconnexion_avec(&[("sub", Value::Null)]));
    let d = v.verifier_deconnexion(&session_seule).await.unwrap();
    assert_eq!(d.sujet(), None);
    let tableau = deconnexion_avec(&[("aud", json!(["autre", CLIENT_CONNEXION]))]);
    assert!(
        v.verifier_deconnexion(&signer_deconnexion(&tableau))
            .await
            .is_ok()
    );
}

// @negative @security — fausse déconnexion : chaque écart est refusé (400), rien n'est révoqué.
#[tokio::test]
async fn deconnexion_refus_types() {
    let b = banc();
    let d = |m: &[(&str, Value)]| signer_deconnexion(&deconnexion_avec(m));
    let cas: Vec<(&str, String, ErreurJeton)> = vec![
        (
            "mal signé",
            signer_typ("a", &CLES.1, Some(TYP_DECONNEXION), &deconnexion()),
            ErreurJeton::Invalide,
        ),
        (
            "expiré",
            d(&[("exp", json!(T0 - TOL))]),
            ErreurJeton::Expire,
        ),
        (
            "exp absent",
            d(&[("exp", Value::Null)]),
            ErreurJeton::Invalide,
        ),
        (
            "autre royaume",
            d(&[("iss", json!("http://127.0.0.1:1/realms/kz-autre"))]),
            ErreurJeton::Invalide,
        ),
        (
            "aud des jetons d'accès",
            d(&[("aud", json!(AUDIENCE))]),
            ErreurJeton::Invalide,
        ),
        (
            "aud absent",
            d(&[("aud", Value::Null)]),
            ErreurJeton::Invalide,
        ),
        (
            "typ JWT",
            signer_typ("a", &CLES.0, Some("JWT"), &deconnexion()),
            ErreurJeton::Invalide,
        ),
        (
            "typ absent",
            signer_typ("a", &CLES.0, None, &deconnexion()),
            ErreurJeton::Invalide,
        ),
        (
            "events absent",
            d(&[("events", Value::Null)]),
            ErreurJeton::Invalide,
        ),
        (
            "autre événement",
            d(&[("events", json!({ "urn:autre": {} }))]),
            ErreurJeton::Invalide,
        ),
        (
            "événement non objet",
            d(&[("events", json!({ EVENEMENT_DECONNEXION: true }))]),
            ErreurJeton::Invalide,
        ),
        (
            "nonce présent",
            d(&[("nonce", json!("n-fictif"))]),
            ErreurJeton::Invalide,
        ),
        (
            "ni sub ni sid",
            d(&[("sub", Value::Null), ("sid", Value::Null)]),
            ErreurJeton::Invalide,
        ),
        (
            "sid hors forme",
            d(&[("sid", json!("a b"))]),
            ErreurJeton::Invalide,
        ),
        (
            "iat absent",
            d(&[("iat", Value::Null)]),
            ErreurJeton::Invalide,
        ),
        (
            "iat dans le futur",
            d(&[("iat", json!(T0 + TOL + 1))]),
            ErreurJeton::Invalide,
        ),
        (
            "jti absent",
            d(&[("jti", Value::Null)]),
            ErreurJeton::Invalide,
        ),
        (
            "jeton d'accès posté",
            signer("a", &CLES.0, &claims()),
            ErreurJeton::Invalide,
        ),
    ];
    for (nom, jeton, attendu) in cas {
        assert_eq!(
            (nom, b.verificateur.verifier_deconnexion(&jeton).await),
            (nom, Err(attendu))
        );
    }
}

// @security — aucun client de connexion configuré : aucune déconnexion acceptée.
#[tokio::test]
async fn deconnexion_fermee_sans_client_de_connexion() {
    let source = Arc::new(SourceFausse::default());
    source.publier(vec![jwk("a", &CLES.0)]);
    let horloge = Arc::new(HorlogeReglable(AtomicI64::new(T0)));
    let ferme = VerificateurKeycloak::new(source, horloge, Configuration::new(EMETTEUR, AUDIENCE));
    assert_eq!(
        ferme
            .verifier_deconnexion(&signer_deconnexion(&deconnexion()))
            .await,
        Err(ErreurJeton::Invalide)
    );
}

// @edge — bornes : iat = maintenant + tolérance accepté ; exp + tolérance = maintenant expiré,
// une seconde avant accepté.
#[tokio::test]
async fn deconnexion_bornes() {
    let b = banc();
    let d = |m: &[(&str, Value)]| signer_deconnexion(&deconnexion_avec(m));
    assert!(
        b.verificateur
            .verifier_deconnexion(&d(&[("iat", json!(T0 + TOL))]))
            .await
            .is_ok()
    );
    assert!(
        b.verificateur
            .verifier_deconnexion(&d(&[("exp", json!(T0 - TOL + 1))]))
            .await
            .is_ok()
    );
}

// @happy @edge @security — bout à bout en mémoire : la déconnexion reçue révoque le jeton
// d'accès de la session ; une fausse déconnexion ne révoque rien ; un jeton d'une nouvelle
// session émis après est accepté.
#[tokio::test]
async fn deconnexion_revoque_le_jeton_d_acces() {
    use kongruenz_kernel::revocation::{Revocations, recevoir_deconnexion};
    use kongruenz_memoire::RevocationsMemoire;

    let b = banc();
    let v = &b.verificateur;
    let r = RevocationsMemoire::new(chrono::Duration::seconds(330));
    let acces = v
        .verifier(&signer("a", &CLES.0, &claims()))
        .await
        .unwrap()
        .habilitation;
    let fausse = signer_typ("a", &CLES.1, Some(TYP_DECONNEXION), &deconnexion());
    assert_eq!(
        recevoir_deconnexion(v, &r, &fausse).await,
        Err(ErreurJeton::Invalide)
    );
    let posee = signer("a", &CLES.0, &claims());
    assert_eq!(
        recevoir_deconnexion(v, &r, &posee).await,
        Err(ErreurJeton::Invalide)
    );
    assert!(r.is_empty());
    assert_eq!(r.est_revoque(&acces).await, Ok(false));
    recevoir_deconnexion(v, &r, &signer_deconnexion(&deconnexion()))
        .await
        .unwrap();
    assert_eq!(r.est_revoque(&acces).await, Ok(true));
    let nouvelle = v
        .verifier(&signer(
            "a",
            &CLES.0,
            &avec(&[("iat", json!(T0 + 1)), ("sid", json!("7f1e-sid-fictif-2"))]),
        ))
        .await
        .unwrap()
        .habilitation;
    assert_eq!(r.est_revoque(&nouvelle).await, Ok(false));
}
