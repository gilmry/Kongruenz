# Architecture de Kongruenz

> Document vivant. Toute évolution se fait par ADR daté dans `docs/adr/`.

## Vision

Écosystème modulaire Rust d'applications métier spécialisées, sobre, durable,
transmissible. Issu de l'audit d'Odoo. Réponse opérationnelle aux cinq constats
du [Manifeste Maury](https://github.com/gilmry/manifest).

## Modèle architectural

**Explicit Architecture** d'Herberto Graça
([herbertograca.com](https://herbertograca.com/2017/11/16/explicit-architecture-01-ddd-hexagonal-onion-clean-cqrs-how-i-put-it-all-together/)).

```
┌───────────────────────────────────────────────────────────────────┐
│ Delivery Mechanisms : Web (Astro+Svelte), CLI, HTTP API, Tauri,    │
│ PostgreSQL, SQLite, Message Brokers (NATS/RabbitMQ)                │
│                                                                    │
│  ┌─────────────────────────────────────────────────────────────┐  │
│  │ Adapters                                                     │  │
│  │ Primary : HTTP controllers, CLI commands, Tauri commands     │  │
│  │ Secondary : Postgres/Sqlite repositories, Brokers, Mailers   │  │
│  │                                                              │  │
│  │  ┌──────────────────────────────────────────────────────┐    │  │
│  │  │ Application Core (par module / bounded context)      │    │  │
│  │  │  ┌────────────────────────────────────────────────┐  │    │  │
│  │  │  │ Application Layer                              │  │    │  │
│  │  │  │  - Application Services                        │  │    │  │
│  │  │  │  - Command Handlers / Query Handlers (CQRS)    │  │    │  │
│  │  │  │  - Ports (traits) : Repository, Notifier…      │  │    │  │
│  │  │  │  - Application Events                          │  │    │  │
│  │  │  │   ┌────────────────────────────────────────┐    │  │    │  │
│  │  │  │   │ Domain Layer                            │    │  │    │  │
│  │  │  │   │  - Domain Services, Domain Events       │    │  │    │  │
│  │  │  │   │  ┌──────────────────────────────────┐   │    │  │    │  │
│  │  │  │   │  │ Domain Model                      │   │    │  │    │  │
│  │  │  │   │  │ Entities, Value Objects,          │   │    │  │    │  │
│  │  │  │   │  │ Aggregates, Invariants            │   │    │  │    │  │
│  │  │  │   │  └──────────────────────────────────┘   │    │  │    │  │
│  │  │  │   └────────────────────────────────────────┘    │  │    │  │
│  │  │  └────────────────────────────────────────────────┘  │    │  │
│  │  └──────────────────────────────────────────────────────┘    │  │
│  │                                                              │  │
│  │  Communication inter-modules : Application Events sur        │  │
│  │  l'EventBus (jamais d'import direct entre modules).          │  │
│  └─────────────────────────────────────────────────────────────┘  │
└───────────────────────────────────────────────────────────────────┘

       Dépendances : toujours vers le centre.
```

## Découpage en crates

```
crates/                  ← partagé par tous les modules
  kongruenz-kernel             Shared Kernel frugal
  kongruenz-event-bus-inmemory EventBus synchrone (mono + tests)
  kongruenz-test-support       Helpers de test partagés

modules/<module>/        ← bounded context autonome
  <module>-domain              Anneau Domain Model + Domain Layer
  <module>-application         Anneau Application Layer (ports, CQRS, events)
  <module>-infrastructure      Adapters secondaires (Postgres, SQLite, brokers)

apps/                    ← assemblages déployables
  kongruenz-monolith           Binaire mono : tous les modules dans un processus
  (à venir)
  kongruenz-tauri-shell        Shell Tauri desktop + mobile
  <module>-microservice        Un module isolé en service
```

## Règles d'isolation (vérifiées par `cargo deny`)

| Crate | Dépendances autorisées | Interdit |
|---|---|---|
| `*-domain` | `kongruenz-kernel`, `serde`, `thiserror` | `sqlx`, `actix-*`, `reqwest`, `tauri`, `tokio` |
| `*-application` | `*-domain`, `kongruenz-kernel`, `async-trait`, `serde`, `thiserror` | adapters concrets |
| `*-infrastructure` | `*-domain`, `*-application`, `kongruenz-kernel`, `sqlx`, `tokio`, … | dépendance entre modules métier |
| `apps/*` | tous les modules | logique métier (juste de l'assemblage) |

## CQRS

Chaque module sépare lecture et écriture :

- **Commands** : intentions de changement → `CommandHandler` → mutation du domaine → persist → `Application Event` publié sur `EventBus`.
- **Queries** : lectures → `QueryHandler` → frappe un Read Model → DTO.

Les Read Models sont **locaux à chaque module**. Pas de Read Model transversal.

## Domain Events & EventBus

- Sérialisés en JSON via `serde`.
- Nommage canonique : `<module>.<aggregate>.<EventName>`, ex. `koprogo.building.BuildingCreated`.
- Deux implémentations du `EventBus` :
  - **`InMemoryEventBus`** (crate `kongruenz-event-bus-inmemory`) — synchrone, parfait en monolithe et en tests.
  - **`MessageBrokerEventBus`** (crate à venir) — NATS/RabbitMQ/Redis Streams, pour le passage en microservices.

## Event Sourcing

**Opt-in par bounded context.** Activé pour les domaines qui exigent un audit
total (assemblées générales, votes, mouvements comptables). Pas activé pour le
CRUD trivial (YAGNI).

Contrat dans le kernel : `EventStore`, `StreamId`, `Version`, `ExpectedVersion`.

## Multi-cible : web + Tauri

- **Web** : adapter primaire `<module>-http` (Actix-web). DB serveur : PostgreSQL.
- **Tauri** : adapter primaire `<module>-tauri`. DB embarquée : SQLite.
- **Synchro** : mécanisme propre (event log + delta sync) — décision détaillée
  dans un ADR futur.

## Pipeline de qualité

À chaque PR, la CI exécute :

```
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
cargo audit
```

Tolérance dette technique : **zéro**. Pas de merge si l'un de ces gates échoue.

## Liens

- [Manifeste Maury](https://github.com/gilmry/manifest) — philosophie et méthode.
- [Article original de Graça](https://herbertograca.com/2017/11/16/explicit-architecture-01-ddd-hexagonal-onion-clean-cqrs-how-i-put-it-all-together/) — modèle architectural.
- [ADR](adr/) — décisions architecturales datées.
- [CLAUDE.md](../CLAUDE.md) — prompt système pour agents IA.
