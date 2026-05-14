# ADR-005 — Erreurs typées partout (`Result<_, Error>`), pas de `Result<_, String>`

## Statut

Accepté.

## Date

2026-05-14.

## Contexte

L'audit de l'ancêtre KoproGo (<https://github.com/gilmry/koprogo>) a
révélé que **95 % des signatures** de fonctions publiques retournent
`Result<_, String>` : entités du domaine, use cases, ports, adapters.

Le module-doc de `backend/src/application/error.rs` reconnaît la dette :

> "Stop using `Result<_, String>` propagation — should be reduced over
> time. Tracked in issues #425, #427."

La conséquence : impossibilité de **brancher** sur un type d'erreur précis
(`match` sur les variantes) côté infrastructure (HTTP, Tauri, CLI), d'où
des conversions fragiles, des messages incohérents, et une perte de
typage de bout en bout.

## Décision

Kongruenz **bannit** `Result<_, String>` dès le jour 1 :

1. **Kernel** : un type `KernelError` (`kongruenz_kernel::result`) couvre
   les primitives transverses (validation `Money`/`EmailAddress`,
   sérialisation, concurrence ES, infra remontée).
2. **Chaque module** : un type `<Module>DomainError` (par ex.
   `KoprogoDomainError`) en *un seul fichier* `<module>-domain/src/error.rs`,
   regroupant toutes les violations d'invariants métier du bounded context.
3. **Application** : les use cases retournent `Result<_, <Module>AppError>`
   ou `Result<_, KernelError>`. Conversion `From<KoprogoDomainError>` →
   `KoprogoAppError` quand utile.
4. **Adapters primaires** (HTTP, Tauri, CLI) : convertissent vers le type
   de leur transport (`actix_web::ResponseError`, `tauri::InvokeError`…)
   sans **jamais** stringifier prématurément.
5. **Adapters secondaires** (Postgres, brokers) : remontent
   `KernelError::Infrastructure(...)` ou un type dédié.

## Anti-patterns refusés

- `fn foo() -> Result<T, String>` → **REJETÉ** en revue.
- `.map_err(|e| e.to_string())` au milieu d'un use case → **REJETÉ**.
- `panic!`, `unwrap`, `expect` en code de production → bloqués par les
  lints workspace (`unwrap_used = "warn"`, `panic = "warn"`).
- Stringification au stockage (logs OK, retour API NON).

## Conséquences

### Positives

- Pattern matching sur les variantes d'erreur dans les tests
  (`assert!(matches!(res, Err(KoprogoDomainError::QuorumNotReached { .. })))`).
- Mapping HTTP cohérent : chaque variante peut se traduire en code de
  statut HTTP/JSON correct (`400` pour validation, `409` pour
  concurrence, `500` pour infra).
- I18n facilitée : la clé de traduction se déduit du nom de la variante.
- Refactor safe : changer une variante casse la compilation des consommateurs.

### Négatives / risques

- Plus de typage = plus de `From` impls à écrire.
- L'ergonomie de `?` exige des conversions explicites parfois verbeuses.
  Acceptable, mitigé par `thiserror::Error` + `#[from]`.

### Suivi

- Lint workspace `clippy::redundant_pattern_matching` activé : capture
  les conversions inutiles.
- Revue mensuelle : chercher `Result<.+, String>` dans le repo → doit
  retourner 0 résultat (hors tests/exemples).
- Migration depuis KoproGo : à chaque agrégat importé, **convertir** les
  `String` errors vers les variantes typées correspondantes.
