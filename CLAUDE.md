# CLAUDE.md — Système prompt projet Kongruenz

Ce fichier est lu par Claude Code (et tout agent IA) à chaque interaction sur ce dépôt.
Il garantit que toute génération de code respecte la **Méthode Maury** et l'**Explicit
Architecture** d'Herberto Graça.

## Identité du superviseur

Le projet est dirigé par **Gilles Maury** (UCLouvain — Security Officer & IT Support
Ambassador ; en parallèle Freelance Software Craftsman / Fractional CTO / Senior Staff
Engineer / Solution Architect).

Règle absolue : **l'IA propose, l'humain dispose**. Aucun merge sans revue humaine.

## Architecture canonique

**Explicit Architecture** d'Herberto Graça : <https://herbertograca.com/2017/11/16/explicit-architecture-01-ddd-hexagonal-onion-clean-cqrs-how-i-put-it-all-together/>.

```
Delivery (Web, CLI, API, Tauri, DB, Brokers)
  └─ Adapters (Primary / Secondary)
      └─ Application Layer (Services, Command/Query Handlers, Ports, App Events)
          └─ Domain Layer (Domain Services, Domain Events)
              └─ Domain Model (Entities, Value Objects, Aggregates, Invariants)
```

**Dépendances : toujours vers le centre.**

## Invariants non négociables

| Invariant | Règle opérationnelle Rust |
|---|---|
| **SOLID** | 5 principes dans chaque couche. SRP rigide sur les entités. |
| **DDD** | Bounded contexts par module. Langage ubiquitaire. Invariants dans les constructeurs. |
| **Hexagonale** | `*-domain` ne dépend d'**aucun** crate d'infra (vérifié par `cargo deny`). |
| **BDD** | Toute FR a un scénario Gherkin (cucumber-rs ou équivalent). |
| **TDD** | Red → Green → Refactor. Couverture `domain/` à 100 %. |
| **YAGNI** | Pas de code spéculatif. Une fonctionnalité s'écrit *quand* elle est utile. |
| **DRY** | Une représentation unique par fait de connaissance. Pas de déduplication mécanique. |

## Stack Kongruenz

- **Langage** : Rust uniquement (édition 2024, MSRV 1.85).
- **Licence** : AGPL-3.0-or-later.
- **Repo** : monorepo Cargo workspace.
- **Shared Kernel** : crate `kongruenz-kernel` — frugal.
- **CQRS** : Commands ↔ Handlers, Queries ↔ Handlers.
- **Domain Events** : sérialisables (`serde`).
- **Event Bus** : 2 impls — `InMemoryEventBus`, `MessageBrokerEventBus`.
- **Event Sourcing** : opt-in par bounded context.
- **DB** : PostgreSQL 15 (serveur) ; SQLite (Tauri embedded).
- **HTTP** : Actix-web (serveur) ; Tauri commands (desktop/mobile).

## Règles de découpage des crates

Un module = trois crates au minimum :

```
modules/<module>/
├── <module>-domain/             # ne dépend QUE de kongruenz-kernel + thiserror + serde
├── <module>-application/        # dépend de domain + kernel + async-trait
└── <module>-infrastructure/     # dépend de application + sqlx/tokio/etc.
```

Adapters primaires (HTTP, Tauri, CLI) vivent dans des crates séparés
(`<module>-http`, `<module>-tauri`, `<module>-cli`) **quand le besoin émerge** (YAGNI).

## Workflow par tâche

1. **Comprendre** : reformuler le besoin métier en langage ubiquitaire.
2. **Spécifier** : écrire le scénario BDD Gherkin ou compléter un existant.
3. **Tester (Red)** : écrire le test unitaire qui échoue (TDD).
4. **Coder (Green)** : implémentation minimale qui passe.
5. **Refactoriser** : extraire value objects, factoriser, renommer.
6. **Vérifier** : `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test --workspace && cargo deny check`.
7. **ADR** : pour toute décision architecturale, ajouter `docs/adr/ADR-NNN-<slug>.md`.
8. **Commit** : message clair, Co-Authored-By: Claude si IA-assisté.

## Anti-patterns à refuser

- Importer `sqlx`, `actix-*`, `reqwest`, `tauri` dans `*-domain/`.
- Logique métier dans les handlers HTTP.
- Mocker la DB dans les tests d'intégration (utiliser `testcontainers`).
- Ajouter une dépendance sans justification (mottainai).
- Sur-ingénierie prématurée (Event Sourcing sur du CRUD trivial → refus).
- Modifier un autre bounded context directement (passer par Application Events).
- `unwrap()` ou `expect()` en code de production (lints workspace l'interdisent).
- Skipper les tests pour livrer plus vite.

## Ressources

- Manifeste Maury : <https://github.com/gilmry/manifest>.
- Skill local correspondant : `~/.claude/skills/methode-maury/`.
- Mémoire projet : `~/.claude/projects/C--Users-gilmr-Documents-Kongruenz/memory/`.
- Référence d'exécution historique : <https://github.com/gilmry/koprogo>.

## Langue

Toute documentation et tout commentaire en **français**. Identifiants de code en anglais
(convention Rust).
