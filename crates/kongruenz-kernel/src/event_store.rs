//! Event Sourcing — primitives **opt-in**.
//!
//! Un bounded context active l'Event Sourcing quand il a besoin d'un audit
//! total **incorruptible** (banking, votes AG, mouvements comptables, signature
//! de contrats). Pour le simple CRUD, ne pas l'activer (YAGNI).
//!
//! ## Pourquoi un chaînage cryptographique ?
//!
//! Un audit log classique + signatures de lignes ne suffit pas quand le
//! régulateur exige que **même l'administrateur système** ne puisse pas
//! falsifier l'historique. Le chaînage `entry_hash = SHA-256(prev_hash ||
//! payload_hash || timestamp || event_type)` rend toute modification ou
//! suppression silencieuse détectable : une vérification rejoue la chaîne
//! et compare au dernier `entry_hash` connu.
//!
//! ## Quand activer ES (critères Maury)
//!
//! Activer ES si **AU MOINS UN** des critères est vrai :
//! 1. Conformité réglementaire qui exige un journal incorruptible
//!    (banking BCT/AML, santé, juridique, élections).
//! 2. Audit métier où chaque changement compte (votes AG, mouvements PCMN,
//!    transmissions immobilières).
//! 3. Besoin de rejouer l'historique pour debug ou reconstruire un état.
//! 4. Besoin d'analyser temporellement les transitions d'état.
//!
//! **Ne PAS activer ES** pour le CRUD trivial — pattern reader+projector + ES
//! coûte plus cher que la simple lecture Postgres directe.
//!
//! Le kernel fournit ici **le contrat** ; les implémentations vivent dans
//! `<module>-infrastructure/`.

use crate::enveloppe::{ActeurId, MessageId, NatureActeur, Role, TypeMessage};
use crate::event_bus::EventEnvelope;
use crate::result::KernelResult;
use crate::time::OccurredAt;
use async_trait::async_trait;
use core::fmt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// Identifiant d'un *stream* d'événements (un par agrégat).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StreamId {
    pub aggregate_type: String,
    pub aggregate_id: Uuid,
}

impl StreamId {
    #[must_use]
    pub fn new(aggregate_type: impl Into<String>, aggregate_id: Uuid) -> Self {
        Self {
            aggregate_type: aggregate_type.into(),
            aggregate_id,
        }
    }
}

impl fmt::Display for StreamId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.aggregate_type, self.aggregate_id)
    }
}

/// Version (séquence) d'un événement dans un stream. Commence à 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Version(pub u64);

impl Version {
    pub const INITIAL: Self = Self(0);

    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0 + 1)
    }
}

/// Politique de concurrence à `append`.
#[derive(Debug, Clone, Copy)]
pub enum ExpectedVersion {
    /// Aucun contrôle : insertion idempotente.
    Any,
    /// Le stream doit être au pile à cette version (concurrence optimiste).
    Exact(Version),
    /// Le stream doit ne pas exister.
    NoStream,
}

/// Hash SHA-256 sur 32 octets — utilisé pour le chaînage et l'intégrité.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Hash32(#[serde(with = "hex_bytes")] pub [u8; 32]);

impl Hash32 {
    /// Genesis = 32 octets à zéro (head du stream à `Version::INITIAL`).
    pub const GENESIS: Self = Self([0u8; 32]);

    #[must_use]
    pub fn is_genesis(&self) -> bool {
        self.0 == [0u8; 32]
    }
}

impl fmt::Display for Hash32 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for b in &self.0 {
            write!(f, "{b:02x}")?;
        }
        Ok(())
    }
}

mod hex_bytes {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(bytes: &[u8; 32], s: S) -> Result<S::Ok, S::Error> {
        let hex = bytes.iter().fold(String::with_capacity(64), |mut acc, b| {
            use std::fmt::Write as _;
            let _ = write!(acc, "{b:02x}");
            acc
        });
        s.serialize_str(&hex)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<[u8; 32], D::Error> {
        let s = String::deserialize(d)?;
        if s.len() != 64 {
            return Err(serde::de::Error::custom("hash must be 64 hex chars"));
        }
        let mut out = [0u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16)
                .map_err(|e| serde::de::Error::custom(format!("hex decode: {e}")))?;
        }
        Ok(out)
    }
}

/// Métadonnées de chaînage et de signature d'un event persisté.
///
/// `entry_hash = SHA-256(prev_hash || payload_hash || timestamp_iso8601 || event_type)`.
/// Toute rupture est détectable par rejeu via `EventStore::verify_chain`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventChainMetadata {
    /// Hash du payload JSON canonique (intégrité par event).
    pub payload_hash: Hash32,
    /// Hash de l'event précédent dans le stream (genesis pour le 1er).
    pub prev_hash: Hash32,
    /// Hash de chaînage de cet event.
    pub entry_hash: Hash32,
    /// Signature ed25519 ou PKCS#11 de `entry_hash` — optionnelle phase 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<Vec<u8>>,
    /// Identifiant logique de la clé qui a signé (`ed25519:key-2026-A`,
    /// `pkcs11:slot1:key3`, etc.).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signed_by: Option<String>,
}

/// Event persisté = enveloppe métier + métadonnées de chaînage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredEvent {
    pub envelope: EventEnvelope,
    pub chain: EventChainMetadata,
}

/// Résultat de vérification d'une chaîne de stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainVerification {
    /// Tous les events vérifiés : `entry_hash` recomputé = stocké, `prev_hash`
    /// du suivant = `entry_hash` du précédent. Aucune signature invalide.
    Valid {
        events_verified: u64,
        last_entry_hash: Hash32,
    },
    /// Rupture détectée à la version indiquée — investigation immédiate
    /// nécessaire (compromission possible).
    Broken {
        at_version: Version,
        reason: ChainBreakReason,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainBreakReason {
    /// Le `prev_hash` ne correspond pas au `entry_hash` de l'event précédent.
    PrevHashMismatch,
    /// Le `payload_hash` recomputé diffère du stocké (payload altéré).
    PayloadHashMismatch,
    /// Le `entry_hash` recomputé diffère du stocké.
    EntryHashMismatch,
    /// Signature présente mais invalide.
    InvalidSignature,
    /// Version sautée (gap dans la séquence).
    VersionGap,
}

/// Event Store — opt-in par bounded context.
///
/// Implémentation typique : PostgreSQL avec table
/// `events(stream_id uuid, version int, payload jsonb, prev_hash bytea,
/// payload_hash bytea, entry_hash bytea, signature bytea, signed_by text, ts
/// timestamptz)` + `UNIQUE(stream_id, version)` pour concurrence optimiste.
#[async_trait]
pub trait EventStore: Send + Sync {
    /// Ajoute des événements au stream. Vérifie `expected`. Calcule
    /// `prev_hash` / `payload_hash` / `entry_hash` et applique la signature
    /// via le port [`EventSigner`] (si configuré).
    ///
    /// Retourne la `Version` du dernier event inséré.
    async fn append(
        &self,
        stream: &StreamId,
        expected: ExpectedVersion,
        events: &[EventEnvelope],
    ) -> KernelResult<Version>;

    /// Charge l'historique d'un stream depuis une version (exclusive).
    async fn load_history(
        &self,
        stream: &StreamId,
        from_version_exclusive: Version,
    ) -> KernelResult<Vec<StoredEvent>>;

    /// Rejoue toute la chaîne d'un stream et vérifie chaque maillon.
    /// Job nightly + on-demand audit régulateur.
    async fn verify_chain(&self, stream: &StreamId) -> KernelResult<ChainVerification>;
}

/// Port de signature — implémenté par les adapters dans
/// `<module>-infrastructure/signing/`. `Ed25519FileSigner` phase 1 (mottainai),
/// `Pkcs11HsmSigner` phase 2 (prod banking), `VaultTransitSigner` alt.
#[async_trait]
pub trait EventSigner: Send + Sync {
    /// Signe un hash. Retourne (signature, `key_id`).
    async fn sign(&self, entry_hash: &Hash32) -> KernelResult<(Vec<u8>, String)>;

    /// Vérifie une signature.
    async fn verify(
        &self,
        entry_hash: &Hash32,
        signature: &[u8],
        key_id: &str,
    ) -> KernelResult<bool>;
}

/// Calcule SHA-256 sur un payload binaire.
#[must_use]
pub fn sha256(data: &[u8]) -> Hash32 {
    let digest = Sha256::digest(data);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    Hash32(out)
}

/// Calcule le hash de chaînage d'un event :
/// `SHA-256(prev_hash || payload_hash || timestamp_rfc3339 || event_type)`.
///
/// Cette fonction est **canonique** : toute implémentation d'`EventStore`
/// doit l'utiliser pour garantir l'interopérabilité (vérification de chaîne
/// par un tiers, anchoring blockchain, audit régulateur).
#[must_use]
pub fn compute_entry_hash(
    prev_hash: &Hash32,
    payload_hash: &Hash32,
    timestamp_rfc3339: &str,
    event_type: &str,
) -> Hash32 {
    let mut hasher = Sha256::new();
    hasher.update(prev_hash.0);
    hasher.update(payload_hash.0);
    hasher.update(timestamp_rfc3339.as_bytes());
    hasher.update(event_type.as_bytes());
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    Hash32(out)
}

// ── Chaînage étendu (ADR-011, story 1.3) ─────────────────────────────────────────────────────

/// Étiquette de format, hachée en tête de chaque entrée.
///
/// Changer l'encodage, c'est changer d'étiquette, jamais réinterpréter une chaîne existante.
/// **Format proposé, à valider avant la
/// première chaîne persistante** (`docs/pilotage/attente-noyau.md`, A-3).
pub const FORMAT_CHAINE: &[u8] = b"kongruenz.audit.v1";

/// Les champs couverts par `hash_entree`, dans l'ordre d'ADR-011 : rien de plus, rien de moins.
///
/// Ne sont **pas** couverts (ADR-011 ne les nomme pas) : `message_id`, `vocabulaire`,
/// `jeton_id`, `trace_id`. Question consignée (A-4).
#[derive(Debug, Clone, Copy)]
pub struct ChampsCouverts<'a> {
    pub hash_precedent: &'a Hash32,
    pub hash_charge: &'a Hash32,
    pub agregat_type: &'a str,
    pub agregat_id: Uuid,
    pub version: Version,
    pub survenu_le: OccurredAt,
    pub type_message: &'a TypeMessage,
    pub acteur: &'a ActeurId,
    pub nature_acteur: NatureActeur,
    pub role: &'a Role,
    pub cause: Option<MessageId>,
}

/// Encodeur à longueur préfixée : chaque champ est précédé de sa longueur en `u64` gros-boutiste,
/// si bien que deux découpages différents ne donnent jamais les mêmes octets.
struct Encodeur(Sha256);

impl Encodeur {
    fn champ(&mut self, octets: &[u8]) {
        // `usize` tient dans `u64` sur toutes les cibles prises en charge.
        let n = octets.len() as u64;
        self.0.update(n.to_be_bytes());
        self.0.update(octets);
    }
}

/// Forme canonique d'une date dans la chaîne : RFC 3339, UTC, six décimales, suffixe `Z`.
#[must_use]
pub fn date_canonique(d: OccurredAt) -> String {
    d.0.format("%Y-%m-%dT%H:%M:%S%.6fZ").to_string()
}

/// `hash_entree` d'ADR-011.
///
/// SHA-256 de l'étiquette de format puis des onze champs couverts, chacun à longueur préfixée.
/// `cause` absente = champ de longueur nulle (un identifiant présent
/// fait toujours 16 octets).
#[must_use]
pub fn calculer_hash_entree(c: &ChampsCouverts<'_>) -> Hash32 {
    let mut e = Encodeur(Sha256::new());
    e.champ(FORMAT_CHAINE);
    e.champ(&c.hash_precedent.0);
    e.champ(&c.hash_charge.0);
    e.champ(c.agregat_type.as_bytes());
    e.champ(c.agregat_id.as_bytes());
    e.champ(&c.version.0.to_be_bytes());
    e.champ(date_canonique(c.survenu_le).as_bytes());
    e.champ(c.type_message.to_string().as_bytes());
    e.champ(c.acteur.as_str().as_bytes());
    e.champ(nature_canonique(c.nature_acteur));
    e.champ(c.role.as_str().as_bytes());
    match c.cause {
        Some(m) => e.champ(m.0.as_bytes()),
        None => e.champ(&[]),
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(&e.0.finalize());
    Hash32(out)
}

const fn nature_canonique(n: NatureActeur) -> &'static [u8] {
    match n {
        NatureActeur::Personne => b"personne",
        NatureActeur::Agent => b"agent",
        NatureActeur::Service => b"service",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash32_genesis_is_all_zero() {
        assert!(Hash32::GENESIS.is_genesis());
        assert_eq!(Hash32::GENESIS.0, [0u8; 32]);
    }

    #[test]
    fn hash32_display_is_lowercase_hex() {
        let h = Hash32([
            0xab, 0xcd, 0xef, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0,
        ]);
        let s = format!("{h}");
        assert!(s.starts_with("abcdef00"));
        assert_eq!(s.len(), 64);
    }

    #[test]
    fn compute_entry_hash_is_deterministic() {
        let prev = Hash32::GENESIS;
        let payload = sha256(b"{\"foo\":\"bar\"}");
        let a = compute_entry_hash(&prev, &payload, "2026-05-14T10:00:00Z", "test.Event");
        let b = compute_entry_hash(&prev, &payload, "2026-05-14T10:00:00Z", "test.Event");
        assert_eq!(a, b);
    }

    #[test]
    fn compute_entry_hash_changes_when_input_changes() {
        let prev = Hash32::GENESIS;
        let payload = sha256(b"{\"foo\":\"bar\"}");
        let a = compute_entry_hash(&prev, &payload, "2026-05-14T10:00:00Z", "test.Event");
        let b = compute_entry_hash(&prev, &payload, "2026-05-14T10:00:01Z", "test.Event");
        assert_ne!(a, b, "timestamp change should alter entry_hash");

        let payload2 = sha256(b"{\"foo\":\"baz\"}");
        let c = compute_entry_hash(&prev, &payload2, "2026-05-14T10:00:00Z", "test.Event");
        assert_ne!(a, c, "payload change should alter entry_hash");

        let d = compute_entry_hash(&prev, &payload, "2026-05-14T10:00:00Z", "test.OtherEvent");
        assert_ne!(a, d, "event_type change should alter entry_hash");
    }

    #[test]
    fn chain_links_correctly() {
        // Simulate a 3-event chain
        let payload1 = sha256(b"event-1");
        let entry1 = compute_entry_hash(&Hash32::GENESIS, &payload1, "2026-05-14T10:00:00Z", "E1");

        let payload2 = sha256(b"event-2");
        let entry2 = compute_entry_hash(&entry1, &payload2, "2026-05-14T10:00:01Z", "E2");

        let payload3 = sha256(b"event-3");
        let entry3 = compute_entry_hash(&entry2, &payload3, "2026-05-14T10:00:02Z", "E3");

        // All distinct, all dependent on the previous.
        assert_ne!(entry1, entry2);
        assert_ne!(entry2, entry3);
        assert_ne!(entry1, entry3);

        // Changing event 2's payload would break entry2 and propagate to entry3.
        let payload2_tampered = sha256(b"event-2-TAMPERED");
        let entry2_tampered =
            compute_entry_hash(&entry1, &payload2_tampered, "2026-05-14T10:00:01Z", "E2");
        let entry3_tampered =
            compute_entry_hash(&entry2_tampered, &payload3, "2026-05-14T10:00:02Z", "E3");
        assert_ne!(
            entry3, entry3_tampered,
            "tampering propagates through chain"
        );
    }
}
