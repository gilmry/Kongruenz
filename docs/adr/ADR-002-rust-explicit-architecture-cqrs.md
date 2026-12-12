# ADR-002 — Rust uniquement + Explicit Architecture + CQRS + Event-Driven

## Statut

Accepté. **Amendé le 2026-12-12** (décision du PO, arrêt B-1) : MSRV portée de 1.85 à **1.89**.

## Date

2026-05-14.

## Contexte

Kongruenz doit :

- garantir une **sobriété d'exécution** mesurable (RAM, CPU, CO₂) ;
- offrir une **sécurité mémoire** absolue (Security Officer chez UCLouvain) ;
- supporter **monolithe → microservices** sans réécrire le métier ;
- supporter **web (API + Astro+Svelte)** et **desktop/mobile (Tauri)** ;
- vivre **30 ans** avec une transmissibilité forte ;
- encoder un **droit local** (Belge, Tunisien…) en invariants compilables.

## Décision

1. **Langage** : **Rust uniquement**, édition 2024, MSRV 1.89 (1.85 jusqu'au 2026-12-12 ; voir l'amendement en fin de document).
2. **Architecture** : **Explicit Architecture d'Herberto Graça** —
   DDD + Hexagonal + Onion + Clean + CQRS + Event-Driven.
3. **CQRS** : sépare Commands (écriture, mutent l'agrégat, publient des
   Application Events) et Queries (lecture, optimisée sur Read Models locaux).
4. **Event-Driven** : `Domain Events` sérialisables (JSON), publiés par un
   `EventBus`. Deux implémentations dans le workspace :
   - `kongruenz-event-bus-inmemory` — synchrone, mono + tests.
   - `kongruenz-event-bus-broker` — asynchrone (NATS/RabbitMQ/Redis), futur.
5. **Event Sourcing** : **opt-in par bounded context**. Activé pour les
   domaines à audit total ; pas activé pour le CRUD trivial.
6. **Shared Kernel** : crate `kongruenz-kernel` — frugal, vérifié par revue.

## Alternatives écartées

- **TypeScript + NestJS** — l'écosystème JS impose des dépendances volumineuses
  ; pas de sécurité mémoire ; runtime gourmand.
- **Go** — DDD plus laborieux (pas de génériques expressifs sur les types,
  pas d'enum riche, gestion d'erreur peu ergonomique pour les invariants).
- **Architecture en couches naïve (sans hexagonale)** — couple le métier à la DB.
- **Microservices d'emblée** — sur-ingénierie prématurée (YAGNI). On commence
  monolithe.
- **Pas de CQRS** — accepté pour les modules très simples au début (YAGNI),
  introduit dès que le Read Model devient distinct du Write Model.

## Conséquences

### Positives

- Sobriété mémoire (KoproGo : 128 MB RAM) et CO₂ (KoproGo : 0,12 g/req).
- Sécurité mémoire absolue (`unsafe_code = "forbid"` workspace-wide).
- Invariants métier codés dans les constructeurs : « une action illégale en
  droit belge ne compile pas ».
- Découplage fort entre modules : aucune dépendance directe ; communication
  via Application Events.
- Compatibilité monolithe ↔ microservices : changer l'impl de `EventBus`
  suffit.
- Tauri natif (Rust côté backend) : un même cœur web + desktop + mobile.

### Négatives / risques

- Pool de développeurs Rust plus restreint que Python/TS.
- Compilation plus lente qu'en interprété.
- Cargo workspace de 17+ crates → temps de build sensible : optimisé par
  `lto = "thin"` et `codegen-units = 1` en release, `opt-level = 0` en dev.

### Suivi

- Mesure des métriques Green IT par module à chaque release.
- Gate review trimestrielle sur la santé du Shared Kernel (anti-bloat).
- ADR dédié à venir pour la stratégie de **synchronisation web ↔ Tauri**.
- ADR dédié à venir pour le **choix du broker** (NATS, RabbitMQ ou Redis Streams).

## Amendement du 2026-12-12 : MSRV 1.89

- **Contexte** : sous rustc 1.85, `cargo deny` (gate plancher) est rouge sur 8 alertes de vulnérabilité (actix-http, time) dont les versions corrigées exigent rustc ≥ 1.88. La story 2.3 (adaptateur HTTP) en était arrêtée (arrêt B-1, `docs/pilotage/attente-associe.md`). La story 0.1 avait déjà trouvé `uuid` exigeant rustc 1.89 sous le résolveur 2.
- **Décision** (PO, 2026-12-12, « amende ADR-002, passe à Rust 1.89 ») : MSRV 1.89 ; `rust-toolchain.toml` et `rust-version` du workspace suivent.
- **Écartée** : rester en 1.85 et ignorer les 8 alertes dans `deny.toml`, ce qui affaiblirait le plancher.
- **Conséquence** : la CI complète est rejouée sous 1.89 ; les branches en cours reçoivent la toolchain à leur prochaine fusion avec `main`.
