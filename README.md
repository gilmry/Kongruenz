# Kongruenz

> Écosystème modulaire Rust de logiciels métier, sobre, durable, transmissible.
> Concrétisation du [Manifeste Maury](https://github.com/gilmry/manifest) appliquée
> à l'[Explicit Architecture](https://herbertograca.com/2017/11/16/explicit-architecture-01-ddd-hexagonal-onion-clean-cqrs-how-i-put-it-all-together/) d'Herberto Graça.

**Auteur** : Gilles Maury (UCLouvain — Security Officer & IT Support Ambassador ;
en parallèle Freelance Software Craftsman / Fractional CTO / Senior Staff Engineer
/ Solution Architect).

**Licence** : [AGPL-3.0-or-later](LICENSE).

## Pourquoi Kongruenz

Tout est parti d'un audit du code d'Odoo : refus du gros ERP monolithique tordu, au
profit d'**applications métier spécialisées, autonomes, frugales et bien
architecturées**, partageant un **Shared Kernel minimal**.

L'écosystème est conçu pour fonctionner :

- **en monolithe aujourd'hui, en microservices demain**, sans réécriture du métier ;
- **en web** (Astro + Svelte + API Rust) **et en desktop/mobile** (Tauri) avec une
  synchronisation propre.

## Modules

| Module | Domaine | Statut |
|---|---|---|
| [koprogo](modules/koprogo/) | Gestion de copropriétés (droit belge, Livre 3 du Code civil) | Scaffold |
| [banko](modules/banko/) | Banque / comptabilité (PCMN belge) | Scaffold |
| [gestudio](modules/gestudio/) | Gestion d'école / ASBL | Scaffold |
| [taginy](modules/taginy/) | Projet de Saïma | Scaffold |
| [digital-flows](modules/digital-flows/) | Projet de Marc | Scaffold |

## Architecture

```
Delivery Mechanisms (Web, CLI, API, Tauri, DB, Brokers)
  └─ Adapters (Primary = controllers / Secondary = repositories)
      └─ Application Layer (Services, Command/Query Handlers, Ports, App Events)
          └─ Domain Layer (Domain Services, Domain Events)
              └─ Domain Model (Entities, Value Objects, Aggregates, Invariants)
```

**Règle d'or** : les dépendances pointent **toujours vers le centre**.

Détail : [docs/architecture.md](docs/architecture.md). Décisions : [docs/adr/](docs/adr/).

## Décisions non négociables

- **Langage** : Rust uniquement (édition 2024, MSRV 1.85).
- **Licence** : AGPL-3.0-or-later.
- **Repo** : monorepo Cargo workspace.
- **Architecture** : Explicit Architecture (DDD + Hexagonal + Onion + CQRS + Event-Driven).
- **Shared Kernel** : crate `kongruenz-kernel`, frugal mais puissant.
- **Bounded contexts** : un par module métier, autonomes.
- **CQRS** : Commands ↔ CommandHandlers, Queries ↔ QueryHandlers.
- **Domain Events** : sérialisables, dispatched par un `EventBus`.
- **Event Bus** : deux implémentations — `InMemoryEventBus` (mono) et `MessageBrokerEventBus` (micro).
- **Event Sourcing** : **opt-in** par bounded context (activé pour AG/votes/comptabilité, pas pour le CRUD).
- **Hexagonale stricte** : aucun `*-domain` ne dépend d'une infra concrète (vérifié par `cargo deny`).

## Arborescence

```
Kongruenz/
├── Cargo.toml                          # workspace
├── README.md
├── LICENSE                              # AGPL-3.0
├── CLAUDE.md                            # system prompt pour agents IA
├── rust-toolchain.toml
├── deny.toml
├── crates/
│   ├── kongruenz-kernel/                # Shared Kernel
│   ├── kongruenz-event-bus-inmemory/    # EventBus synchrone
│   └── kongruenz-test-support/          # fakes + builders
├── modules/
│   ├── koprogo/   ├─ domain ─ application ─ infrastructure
│   ├── banko/     ├─ domain ─ application ─ infrastructure
│   ├── gestudio/  ├─ domain ─ application ─ infrastructure
│   ├── taginy/    ├─ domain ─ application ─ infrastructure
│   └── digital-flows/ ├─ domain ─ application ─ infrastructure
├── apps/
│   └── kongruenz-monolith/              # binaire assemblant tous les modules
├── docs/
│   ├── architecture.md
│   └── adr/
│       ├── ADR-001-pourquoi-kongruenz.md
│       └── ADR-002-rust-et-explicit-architecture.md
└── .github/
    └── workflows/ci.yml
```

## Démarrage rapide

```bash
# Compiler le workspace
cargo build --workspace

# Lancer les tests
cargo test --workspace

# Vérifier le formatage et les lints
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings

# Garde-fous architecturaux
cargo deny check

# Lancer le monolithe en local
cargo run -p kongruenz-monolith
```

## Contribuer

Le projet suit la **Méthode Maury** : TOGAF → BMAD → Scrum → Nexus → SAFe (essentiel) → ITIL.

- Chaque décision architecturale significative est consignée dans un [ADR](docs/adr/).
- Chaque nouvelle fonctionnalité débute par un scénario BDD (Gherkin) et un test TDD.
- Aucun PR n'est mergé sans : `cargo fmt` OK, `cargo clippy` 0 warning, `cargo test` vert, `cargo deny` OK.
- Code public, transparence assumée, transmissibilité long terme.

Voir [CLAUDE.md](CLAUDE.md) pour le prompt système à donner à un agent IA travaillant sur ce dépôt.

## Référence philosophique

Manifeste Maury : <https://github.com/gilmry/manifest>.

Sept générations de responsabilité. Mottainai. L'IA propose, l'humain dispose.
