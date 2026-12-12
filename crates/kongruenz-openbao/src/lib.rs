//! Signataire OpenBao transit (story 1.9, ADR-011).
//!
//! L'OS signe par le moteur `transit` d'OpenBao, avec une clé `ed25519` **non exportable** :
//! il ne voit jamais la clé privée. Une signature OpenBao (`vault:v<N>:<base64>`) devient une
//! [`SignatureEntree`] dont l'identifiant de clé nomme la version (`<prefixe>-v<N>`). Les clés
//! publiques de chaque version, lues par l'API, forment un [`Trousseau`] : la vérification est la
//! **même routine** que pour la signature locale.
//!
//! Le connecteur refuse une clé qui n'est pas `ed25519` ou qui est exportable. Le jeton d'accès
//! n'apparaît dans aucun `Debug` ni message d'erreur.
//!
//! Perte d'OpenBao (scellé, VPS perdu) : la vérification ne l'appelle jamais. Avec un registre
//! ([`SignataireOpenBao::avec_registre`]), les clés publiques sont consignées à la connexion, et
//! de nouveau **avant** de rendre la première signature d'une version encore inconnue : aucune
//! entrée n'est signée par une clé absente du registre. Un registre qui porte déjà une autre clé
//! sous le même identifiant (OpenBao recréé, `v1` régénérée) fait refuser la signature.
//!
//! Authentification : un jeton OpenBao fourni à la construction. La connexion par compte de
//! service Kubernetes (`auth/kubernetes/login`) n'est pas prouvée en local (A-10).

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use async_trait::async_trait;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use kongruenz_kernel::audit::{CleId, ErreurSignataire, Signataire, SignatureEntree, Trousseau};
use kongruenz_kernel::cles::{ErreurRegistre, RegistreCles, archiver};
use kongruenz_kernel::event_store::Hash32;
use serde::Deserialize;
use thiserror::Error;

/// Jeton d'accès à OpenBao. Jamais affiché : `Debug` le masque, il n'a pas de `Display`.
pub struct JetonAcces(String);

impl JetonAcces {
    /// Un jeton (lu d'un fichier monté ou d'une connexion, jamais d'un journal).
    #[must_use]
    pub const fn new(jeton: String) -> Self {
        Self(jeton)
    }
}

impl std::fmt::Debug for JetonAcces {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("JetonAcces(***)")
    }
}

/// Refus de la connexion au signataire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ErreurConnexion {
    #[error("OpenBao indisponible")]
    Indisponible,
    #[error("clé de transit introuvable ou accès refusé")]
    Refusee,
    #[error("description de clé hors forme")]
    HorsForme,
    #[error("la clé de transit n'est pas ed25519")]
    PasEd25519,
    #[error("la clé de transit est exportable")]
    Exportable,
    #[error("préfixe d'identifiant de clé hors forme")]
    PrefixeHorsForme,
    /// Le registre des clés publiques a refusé ou n'a pas répondu.
    #[error("registre des clés : {0}")]
    Registre(ErreurRegistre),
}

/// Description d'une clé de transit, telle que la rend `GET /v1/<montage>/keys/<nom>`.
#[derive(Debug, Deserialize)]
struct ReponseCle {
    data: DonneesCle,
}

/// Type et exportabilité, lus d'abord : la forme de `keys` dépend du type de clé.
#[derive(Debug, Deserialize)]
struct ReponseType {
    data: TypeCle,
}

#[derive(Debug, Deserialize)]
struct TypeCle {
    #[serde(rename = "type")]
    type_cle: String,
    exportable: bool,
}

#[derive(Debug, Deserialize)]
struct DonneesCle {
    latest_version: u64,
    keys: BTreeMap<String, VersionCle>,
}

#[derive(Debug, Deserialize)]
struct VersionCle {
    public_key: String,
}

/// Clé de transit vérifiée : versions et clés publiques.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleTransit {
    /// Dernière version de la clé (celle qui signe).
    pub derniere: u64,
    /// Clé publique brute (32 octets) de chaque version.
    pub publiques: BTreeMap<u64, Vec<u8>>,
}

/// Lit la description d'une clé de transit et la refuse si elle n'est pas `ed25519` ou si elle
/// est exportable.
///
/// # Errors
/// [`ErreurConnexion::HorsForme`], [`ErreurConnexion::PasEd25519`],
/// [`ErreurConnexion::Exportable`].
pub fn lire_cle(octets: &[u8]) -> Result<CleTransit, ErreurConnexion> {
    let t: ReponseType = serde_json::from_slice(octets).map_err(|_| ErreurConnexion::HorsForme)?;
    if t.data.type_cle != "ed25519" {
        return Err(ErreurConnexion::PasEd25519);
    }
    if t.data.exportable {
        return Err(ErreurConnexion::Exportable);
    }
    let r: ReponseCle = serde_json::from_slice(octets).map_err(|_| ErreurConnexion::HorsForme)?;
    let mut publiques = BTreeMap::new();
    for (version, cle) in r.data.keys {
        let version: u64 = version.parse().map_err(|_| ErreurConnexion::HorsForme)?;
        let octets = STANDARD
            .decode(cle.public_key)
            .map_err(|_| ErreurConnexion::HorsForme)?;
        publiques.insert(version, octets);
    }
    if !publiques.contains_key(&r.data.latest_version) {
        return Err(ErreurConnexion::HorsForme);
    }
    Ok(CleTransit {
        derniere: r.data.latest_version,
        publiques,
    })
}

/// Lit une signature de transit `vault:v<N>:<base64>` : la version de clé et les octets.
///
/// # Errors
/// [`ErreurSignataire::ReponseHorsForme`] si le préfixe, la version ou le base64 sont hors forme,
/// ou si la signature n'a pas 64 octets (Ed25519).
pub fn lire_signature(texte: &str) -> Result<(u64, Vec<u8>), ErreurSignataire> {
    let mut parties = texte.splitn(3, ':');
    let (Some("vault"), Some(v), Some(b64)) = (parties.next(), parties.next(), parties.next())
    else {
        return Err(ErreurSignataire::ReponseHorsForme);
    };
    let version = v
        .strip_prefix('v')
        .and_then(|n| n.parse::<u64>().ok())
        .filter(|n| *n >= 1)
        .ok_or(ErreurSignataire::ReponseHorsForme)?;
    let octets = STANDARD
        .decode(b64)
        .map_err(|_| ErreurSignataire::ReponseHorsForme)?;
    if octets.len() != 64 {
        return Err(ErreurSignataire::ReponseHorsForme);
    }
    Ok((version, octets))
}

fn cle_id(prefixe: &str, version: u64) -> Result<CleId, ErreurConnexion> {
    CleId::try_from(format!("{prefixe}-v{version}")).map_err(|_| ErreurConnexion::PrefixeHorsForme)
}

/// Le trousseau des clés publiques d'une clé de transit, sous les identifiants `<prefixe>-v<N>`.
///
/// # Errors
/// [`ErreurConnexion::PrefixeHorsForme`] ; [`ErreurConnexion::HorsForme`] si une clé publique
/// est refusée par le trousseau.
pub fn trousseau(prefixe: &str, cle: &CleTransit) -> Result<Trousseau, ErreurConnexion> {
    let mut t = Trousseau::new();
    for (version, publique) in &cle.publiques {
        t.ajouter(cle_id(prefixe, *version)?, publique)
            .map_err(|_| ErreurConnexion::HorsForme)?;
    }
    Ok(t)
}

/// Signataire par OpenBao transit.
pub struct SignataireOpenBao {
    client: reqwest::Client,
    /// `<adresse>/v1/<montage>` sans barre finale.
    base: String,
    nom: String,
    prefixe: String,
    jeton: JetonAcces,
    derniere: AtomicU64,
    /// Registre des clés publiques, s'il y en a un.
    registre: Option<Arc<dyn RegistreCles>>,
    /// Plus haute version consignée au registre.
    archivee: AtomicU64,
}

impl std::fmt::Debug for SignataireOpenBao {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignataireOpenBao")
            .field("base", &self.base)
            .field("nom", &self.nom)
            .field("prefixe", &self.prefixe)
            .field("jeton", &self.jeton)
            .field("registre", &self.registre.is_some())
            .finish_non_exhaustive()
    }
}

impl SignataireOpenBao {
    /// Se connecte à la clé `nom` du montage transit `montage` et la vérifie (`ed25519`, non
    /// exportable). `prefixe` nomme les clés dans la chaîne (`<prefixe>-v<N>`).
    ///
    /// # Errors
    /// Voir [`ErreurConnexion`].
    pub async fn connecter(
        adresse: &str,
        montage: &str,
        nom: &str,
        prefixe: &str,
        jeton: JetonAcces,
    ) -> Result<Self, ErreurConnexion> {
        cle_id(prefixe, 1)?;
        let s = Self {
            client: reqwest::Client::new(),
            base: format!("{}/v1/{montage}", adresse.trim_end_matches('/')),
            nom: nom.to_owned(),
            prefixe: prefixe.to_owned(),
            jeton,
            derniere: AtomicU64::new(0),
            registre: None,
            archivee: AtomicU64::new(0),
        };
        let cle = s.cle().await?;
        s.derniere.store(cle.derniere, Ordering::Release);
        Ok(s)
    }

    /// Attache un registre des clés publiques et y consigne dès maintenant toutes les versions.
    ///
    /// # Errors
    /// [`ErreurConnexion::Registre`] (dont `Conflit` : une version porte une autre clé que celle
    /// déjà consignée) ; celles de [`Self::cle`].
    pub async fn avec_registre(
        mut self,
        registre: Arc<dyn RegistreCles>,
    ) -> Result<Self, ErreurConnexion> {
        self.registre = Some(registre);
        self.archiver().await?;
        Ok(self)
    }

    /// Consigne au registre les clés publiques de toutes les versions relues d'OpenBao.
    async fn archiver(&self) -> Result<u64, ErreurConnexion> {
        let Some(registre) = &self.registre else {
            return Ok(0);
        };
        let cle = self.cle().await?;
        archiver(registre.as_ref(), &trousseau(&self.prefixe, &cle)?)
            .await
            .map_err(ErreurConnexion::Registre)?;
        self.archivee.fetch_max(cle.derniere, Ordering::AcqRel);
        Ok(cle.derniere)
    }

    /// Relit la clé de transit (versions, clés publiques) et la vérifie de nouveau.
    ///
    /// # Errors
    /// Voir [`ErreurConnexion`].
    pub async fn cle(&self) -> Result<CleTransit, ErreurConnexion> {
        let r = self
            .client
            .get(format!("{}/keys/{}", self.base, self.nom))
            .header("X-Vault-Token", &self.jeton.0)
            .send()
            .await
            .map_err(|_| ErreurConnexion::Indisponible)?;
        if r.status().is_server_error() {
            return Err(ErreurConnexion::Indisponible);
        }
        if !r.status().is_success() {
            return Err(ErreurConnexion::Refusee);
        }
        let octets = r.bytes().await.map_err(|_| ErreurConnexion::Indisponible)?;
        let cle = lire_cle(&octets)?;
        self.derniere.fetch_max(cle.derniere, Ordering::AcqRel);
        Ok(cle)
    }

    /// Le trousseau de toutes les versions de la clé, relu d'OpenBao.
    ///
    /// # Errors
    /// Voir [`ErreurConnexion`].
    pub async fn trousseau(&self) -> Result<Trousseau, ErreurConnexion> {
        trousseau(&self.prefixe, &self.cle().await?)
    }
}

#[derive(Debug, Deserialize)]
struct ReponseSignature {
    data: DonneesSignature,
}

#[derive(Debug, Deserialize)]
struct DonneesSignature {
    signature: String,
}

#[async_trait]
impl Signataire for SignataireOpenBao {
    async fn signer(&self, hash_entree: &Hash32) -> Result<SignatureEntree, ErreurSignataire> {
        let corps =
            serde_json::to_vec(&serde_json::json!({ "input": STANDARD.encode(hash_entree.0) }))
                .map_err(|_| ErreurSignataire::Refuse)?;
        let r = self
            .client
            .post(format!("{}/sign/{}", self.base, self.nom))
            .header("X-Vault-Token", &self.jeton.0)
            .header("Content-Type", "application/json")
            .body(corps)
            .send()
            .await
            .map_err(|_| ErreurSignataire::Indisponible)?;
        if r.status().is_server_error() {
            return Err(ErreurSignataire::Indisponible);
        }
        if !r.status().is_success() {
            return Err(ErreurSignataire::Refuse);
        }
        let octets = r
            .bytes()
            .await
            .map_err(|_| ErreurSignataire::Indisponible)?;
        let rep: ReponseSignature =
            serde_json::from_slice(&octets).map_err(|_| ErreurSignataire::ReponseHorsForme)?;
        let (version, signature) = lire_signature(&rep.data.signature)?;
        self.derniere.fetch_max(version, Ordering::AcqRel);
        if self.registre.is_some() && version > self.archivee.load(Ordering::Acquire) {
            // Nouvelle version (rotation) : la consigner avant de rendre la signature.
            match self.archiver().await {
                Ok(archivee) if archivee >= version => {}
                Err(
                    ErreurConnexion::Indisponible
                    | ErreurConnexion::Registre(ErreurRegistre::Indisponible),
                ) => return Err(ErreurSignataire::Indisponible),
                Ok(_) | Err(_) => return Err(ErreurSignataire::Refuse),
            }
        }
        Ok(SignatureEntree {
            cle_id: cle_id(&self.prefixe, version)
                .map_err(|_| ErreurSignataire::ReponseHorsForme)?,
            octets: signature,
        })
    }

    fn cle_courante(&self) -> CleId {
        // Le préfixe est contrôlé à la connexion et la version est au moins 1.
        cle_id(&self.prefixe, self.derniere.load(Ordering::Acquire).max(1))
            .unwrap_or_else(|_| unreachable!())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn description(type_cle: &str, exportable: bool) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "data": {
                "type": type_cle,
                "exportable": exportable,
                "latest_version": 2,
                "keys": {
                    "1": { "public_key": STANDARD.encode([1u8; 32]), "creation_time": "x" },
                    "2": { "public_key": STANDARD.encode([2u8; 32]), "name": "ed25519" }
                },
                "supports_signing": true
            }
        }))
        .unwrap()
    }

    // @happy — une clé ed25519 non exportable se lit avec ses versions.
    #[test]
    fn cle_ed25519_non_exportable() {
        let c = lire_cle(&description("ed25519", false)).unwrap();
        assert_eq!(c.derniere, 2);
        assert_eq!(c.publiques[&1], vec![1u8; 32]);
        assert_eq!(c.publiques[&2], vec![2u8; 32]);
    }

    // @security — une clé exportable ou d'un autre type est refusée.
    #[test]
    fn cle_exportable_ou_autre_type_refusee() {
        assert_eq!(
            lire_cle(&description("ed25519", true)),
            Err(ErreurConnexion::Exportable)
        );
        assert_eq!(
            lire_cle(&description("aes256-gcm96", false)),
            Err(ErreurConnexion::PasEd25519)
        );
        assert_eq!(lire_cle(b"{}"), Err(ErreurConnexion::HorsForme));
        // Clé symétrique : `keys` porte des dates, pas des clés publiques ; le type tranche.
        let aes = serde_json::json!({
            "data": { "type": "aes256-gcm96", "exportable": false, "latest_version": 1,
                      "keys": { "1": 1_765_000_000 } }
        });
        assert_eq!(
            lire_cle(&serde_json::to_vec(&aes).unwrap()),
            Err(ErreurConnexion::PasEd25519)
        );
    }

    // @edge — la signature de transit se lit avec sa version ; tout écart est hors forme.
    #[test]
    fn lecture_des_signatures() {
        let sig = STANDARD.encode([7u8; 64]);
        assert_eq!(
            lire_signature(&format!("vault:v3:{sig}")),
            Ok((3, vec![7u8; 64]))
        );
        for faux in [
            format!("vault:v0:{sig}"),
            format!("vault:3:{sig}"),
            format!("bao:v3:{sig}"),
            format!("vault:v3:{}", STANDARD.encode([7u8; 63])),
            "vault:v3:@@".to_owned(),
            "vault:v3".to_owned(),
        ] {
            assert_eq!(
                lire_signature(&faux),
                Err(ErreurSignataire::ReponseHorsForme),
                "{faux}"
            );
        }
    }

    // @security — le jeton ne s'affiche pas.
    #[test]
    fn jeton_masque() {
        let j = JetonAcces::new("s.jeton-fictif-de-test".into());
        assert_eq!(format!("{j:?}"), "JetonAcces(***)");
    }

    fn eteint() -> SignataireOpenBao {
        // Port 1 de la boucle locale : rien n'y écoute, la connexion est refusée.
        SignataireOpenBao {
            client: reqwest::Client::new(),
            base: "http://127.0.0.1:1/v1/transit".into(),
            nom: "kz-audit".into(),
            prefixe: "bao".into(),
            jeton: JetonAcces::new("jeton-fictif".into()),
            derniere: AtomicU64::new(1),
            registre: None,
            archivee: AtomicU64::new(0),
        }
    }

    // @negative — OpenBao indisponible (scellé, perdu) : `signataire_indisponible`, `auditer`
    // n'ajoute aucune entrée non signée, et la chaîne déjà écrite vérifie encore sur le registre
    // des clés publiques, sans OpenBao.
    #[tokio::test]
    async fn indisponible_aucune_entree() {
        use kongruenz_kernel::audit::ErreurAudit;
        use kongruenz_kernel::audit::Verdict;
        use kongruenz_kernel::cles::{archiver, verifier_flux};
        use kongruenz_kernel::enveloppe::{
            ActeurId, Enveloppe, JetonId, MessageId, NatureActeur, NomType, Role, Segment, TraceId,
            TypeMessage, Vocabulaire,
        };
        use kongruenz_kernel::event_store::{StreamId, Version};
        use kongruenz_kernel::faits::{ErreurAuditer, LectureAudit, auditer};
        use kongruenz_kernel::time::OccurredAt;
        use kongruenz_kernel::vocabulaire::Charge;
        use kongruenz_memoire::MagasinAuditMemoire;
        use kongruenz_memoire::{RegistreClesMemoire, SignataireLocal};

        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Proposee {
            n: u32,
        }
        impl Charge for Proposee {
            fn convient_a(&self, t: &TypeMessage) -> bool {
                t.nom_qualifie() == "associe.rfc.Proposee"
            }
        }

        let s = eteint();
        assert_eq!(
            s.signer(&Hash32([0; 32])).await,
            Err(ErreurSignataire::Indisponible)
        );
        let agregat = uuid::Uuid::now_v7();
        let env = |v| {
            Enveloppe::constructeur()
                .message_id(MessageId::new())
                .type_message(TypeMessage::new(
                    Segment::try_from("associe").unwrap(),
                    Segment::try_from("rfc").unwrap(),
                    NomType::try_from("Proposee").unwrap(),
                    std::num::NonZeroU64::MIN,
                ))
                .vocabulaire(Vocabulaire::AdconEvenement)
                .survenu_le(OccurredAt(chrono::Utc::now()))
                .agregat_id(agregat)
                .agregat_version(Version(v))
                .acteur(ActeurId::try_from("sujet-fictif-1").unwrap())
                .nature_acteur(NatureActeur::Personne)
                .role(Role::try_from("associe").unwrap())
                .jeton_id(JetonId::try_from("jti-fictif-1").unwrap())
                .trace_id(TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736").unwrap())
                .cause(MessageId::new())
                .construire()
                .unwrap()
        };
        let magasin = MagasinAuditMemoire::default();
        // Avant la panne : une entrée signée, sa clé publique consignée au registre.
        let registre = RegistreClesMemoire::new();
        let avant = SignataireLocal::new("bao").unwrap();
        archiver(&registre, &avant.trousseau()).await.unwrap();
        auditer(
            &magasin,
            &avant,
            env(1),
            &Proposee { n: 1 },
            MessageId::new(),
            &(),
        )
        .await
        .unwrap();
        let r = auditer(
            &magasin,
            &s,
            env(2),
            &Proposee { n: 2 },
            MessageId::new(),
            &(),
        )
        .await;
        assert!(
            matches!(
                r,
                Err(ErreurAuditer::Audit(ErreurAudit::Signataire(
                    ErreurSignataire::Indisponible
                )))
            ),
            "{r:?}"
        );
        assert_eq!(
            magasin
                .charger(&StreamId::new("associe.rfc", agregat))
                .await
                .map(|v| v.len()),
            Ok(1)
        );
        assert!(matches!(
            verifier_flux(&magasin, &registre, &StreamId::new("associe.rfc", agregat)).await,
            Ok(Verdict::Intacte { entrees: 1, .. })
        ));
    }

    // @negative — connexion impossible : `Indisponible`, sans attendre ni réessayer.
    #[tokio::test]
    async fn connexion_indisponible() {
        assert_eq!(
            SignataireOpenBao::connecter(
                "http://127.0.0.1:1",
                "transit",
                "kz-audit",
                "bao",
                JetonAcces::new("jeton-fictif".into())
            )
            .await
            .map(|_| ()),
            Err(ErreurConnexion::Indisponible)
        );
    }
}
