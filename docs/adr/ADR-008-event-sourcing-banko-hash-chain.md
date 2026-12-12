# ADR-008 — Event Sourcing pour `banko` avec chaînage cryptographique

## Statut

Accepté, puis **Remplacé en partie** (décision du PO, 2026-12-12) par **ADR-011** (audit chaîné signé au noyau : le hachage couvre l'objet et sa version, l'acteur entre dans l'enveloppe chaînée, la signature est obligatoire) et par l'inventaire des modules retirés (`docs/conception/inventaire-modules-retires.md`, Banko retiré le 2026-12-12). Le principe de la chaîne de hachages reste la base.

## Date

2026-05-14.

## Contexte

L'audit du dépôt ancêtre [BANKO](https://github.com/gilmry/BANKO) (2026-05-14) a révélé :

- Le `event_store` actuel **n'a pas** de `prev_hash`, `payload_hash`, `signature` ni `UNIQUE(stream_id, version)`. Aucune concurrence optimiste, aucun chaînage cryptographique.
- L'agrégat `Account` est **CRUD avec `movements: Vec<Movement>` inline** et émet des events **en parallèle** : le journal d'events est purement décoratif, pas la source de vérité.
- Un `HashChainEntry` existe **ailleurs** (`crates/domain/src/governance/hash_chain.rs`), avec `current_hash = SHA256(prev || data_hash || timestamp)`, mais sert l'audit log gouvernance, pas l'event store.

Le régulateur (BCT, BNB, AML/CFT, FATF) exige un journal d'événements **incorruptible** que même l'administrateur système ne peut pas falsifier. Un audit log + signatures de lignes ne suffit pas : l'admin peut supprimer une ligne et resigner le bloc. Il faut un chaînage cryptographique qui rend toute modification détectable.

L'analyse comparative Grok ("ES pas obligatoire, audit log suffit à 90 %") **ne s'applique pas** au banking soumis à AML/CFT. Le 10 % qui reste, c'est précisément `banko`.

## Décision

Kongruenz/`banko` adopte **l'Event Sourcing intégral** comme stratégie de persistance, avec chaînage cryptographique au niveau **kernel** :

### 1. Tous les agrégats critiques sont event-sourced

`Account`, `Customer`, `Loan`, `Payment`, `Transaction`, `JournalEntry` — **state = `fold(events)`**, pas de dual-track. Plus de `movements: Vec<Movement>` inline. Snapshots threshold 100 events (configurable).

### 2. Schéma `events` étendu dans `kongruenz-kernel`

Table cible PostgreSQL :

```sql
CREATE TABLE events (
    sequence_number BIGSERIAL PRIMARY KEY,
    event_id UUID NOT NULL UNIQUE,
    stream_id UUID NOT NULL,
    stream_type VARCHAR(100) NOT NULL,       -- e.g. 'banko.account'
    event_type VARCHAR(100) NOT NULL,
    version INTEGER NOT NULL,                -- per-stream
    payload JSONB NOT NULL,
    metadata JSONB NOT NULL DEFAULT '{}',    -- correlation, causation, actor, juridiction
    payload_hash BYTEA NOT NULL,             -- SHA-256(payload canonique)
    prev_hash BYTEA NOT NULL,                -- genesis = 32 zero bytes
    entry_hash BYTEA NOT NULL,               -- SHA-256(prev_hash || payload_hash || ts_rfc3339 || event_type)
    signature BYTEA,                          -- ed25519 ou PKCS#11 — nullable phase 1
    signed_by VARCHAR(100),                   -- key_id
    timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (stream_id, version)               -- optimistic concurrency
);
```

### 3. Calcul canonique du `entry_hash`

Fonction `kongruenz_kernel::event_store::compute_entry_hash(prev, payload, ts_rfc3339, event_type) -> Hash32` exposée publiquement. **Toute implémentation doit utiliser cette fonction** pour garantir l'interopérabilité (vérification par un tiers, anchoring blockchain, audit régulateur).

### 4. Port `EventSigner` + adapters

```rust
#[async_trait]
pub trait EventSigner: Send + Sync {
    async fn sign(&self, entry_hash: &Hash32) -> KernelResult<(Vec<u8>, String)>;
    async fn verify(&self, entry_hash: &Hash32, signature: &[u8], key_id: &str) -> KernelResult<bool>;
}
```

Implémentations prévues :
- **Phase 1** : `Ed25519FileSigner` (clé privée chiffrée age, stockée dans Vault).
- **Phase 2** : `Pkcs11HsmSigner` (HSM SoftHSM en dev, slot HSM matériel en prod).
- **Phase 3** : `VaultTransitSigner` (HashiCorp Vault Transit engine).

### 5. Job nightly `verify_all_chains`

Workflow GHA mensuel `verify-chains.yml` + on-demand audit régulateur : `EventStore::verify_chain(stream)` rejoue toute la chaîne et compare au dernier `entry_hash` connu. Toute rupture (`ChainBreakReason`) déclenche une alerte P1.

## Alternatives écartées

- **Pas d'ES, juste audit log + signatures** : insuffisant pour banking (cf. contexte).
- **ES sans chaînage crypto** : l'admin peut supprimer un event silencieusement.
- **Chaînage géré dans chaque module** : risque de divergence d'implémentation entre `banko` et un futur `voting` ou `health`. Le kernel doit fournir le contrat ET la fonction canonique.
- **Stockage exotique (EventStoreDB, KurrentDB)** : adds vendor lock-in. Postgres est suffisant pour le débit attendu (< 10 000 events/s) et plus transmissible (sobriété Maury).

## Conséquences

### Positives

- **Immutabilité réglementaire incorruptible** : toute modification du journal est détectable par `verify_chain`.
- **Audit régulateur trivial** : `gh action run verify-chains` → rapport vérifiable.
- **Pattern reader+projector** : lectures rapides via Read Models projetés, écritures append-only sécurisées.
- **Anchoring blockchain optionnel** (ADR-011 à venir) : publier périodiquement le `last_entry_hash` sur OpenTimestamps ou Polygon pour preuve d'antériorité externe.

### Négatives / risques

- Coût computationnel SHA-256 par event (négligeable < 1 µs).
- Coût opérationnel HSM en phase 2 (signature ~10 ms/event sur SoftHSM, < 1 ms sur HSM matériel).
- Versioning d'events à anticiper (upcasting, schemas) — déjà couvert par `EventEnvelope::version`.

### Suivi

- **ADR-009** : `banko-compliance` bounded context séparé (règles évolutives ≠ ES).
- **ADR-010** : Maker-Checker via events (`*RequestedByMaker`, `*ApprovedByChecker`).
- **ADR-011** (futur) : Anchoring OpenTimestamps des chaînes banko.

## Référence

- Mémoire : `feedback_event_sourcing_banko.md`, `feedback_banko_audit.md`.
- Skill : `~/.claude/skills/methode-maury/references/hybrid-domain-driven.md`.
- Kernel : `kongruenz-kernel::event_store` v0.2.0 (étendu 2026-05-14).
