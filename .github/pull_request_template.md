## Description

<!-- 2-3 phrases qui résument le « pourquoi » de la PR (pas le « quoi », visible dans le diff). -->

## Lien

- Refs / Closes #___
- ADR : `docs/adr/ADR-___-___.md` (si décision structurelle)

## Type de changement

- [ ] `feat:` nouvelle capacité
- [ ] `fix:` correction de bug
- [ ] `refactor:` refactoring sans changement de comportement
- [ ] `docs:` documentation
- [ ] `test:` ajout/correction de tests
- [ ] `ci:` workflows GitHub Actions
- [ ] `infra:` Terraform / Ansible / Helm / Kustomize / ArgoCD
- [ ] `a11y:` accessibilité (WCAG 2.1 AA)
- [ ] `i18n:` internationalisation

## Impact par couche hexagonale

- [ ] **Domain** — invariants métier, value objects, agrégats, domain events
- [ ] **Application** — use cases, ports, command/query handlers, application events
- [ ] **Infrastructure** — adapters secondaires (DB, broker, mailer, ...)
- [ ] **Adapter primaire** — HTTP / Tauri / CLI
- [ ] **Frontend** — components, pages, services, validators, guards
- [ ] **IaC** — Terraform, Ansible, Helm, K8s manifests
- [ ] **Kernel** — `kongruenz-kernel` (transverse à plusieurs modules)

## Définition de Done — Checklist obligatoire

### Tests

- [ ] Tests unitaires `domain` à 100 % de branche
- [ ] Au moins un test `@negative` qui aurait cassé un stub
- [ ] Tests BDD Gherkin en langage ubiquitaire (si FR métier)
- [ ] Tests E2E si workflow multi-acteur
- [ ] Tests `@security` (RBAC) sur tous endpoints touchés
- [ ] Tests `@multitenant` (`WHERE organization_id`) sur listings touchés

### Anti-patterns Maury (cf. `.claude/rules/CRITICAL.md`)

- [ ] Pas de `Result<_, String>` (utiliser type d'erreur typé)
- [ ] Pas de `f64` sur monétaire / tantièmes (`rust_decimal::Decimal`)
- [ ] Pas de `.unwrap()` / `.expect()` / `panic!()` hors tests
- [ ] Pas de `: any` / `as any` en TypeScript hors tests
- [ ] Pas de `localStorage` pour token/secret
- [ ] Pas de `use sqlx/actix/tokio/tauri/axum` dans `*-domain/`
  (vérifié par hook `pretool-deny-hexagonal-violation.sh`)
- [ ] Pas de `Uuid::nil()` / `TODO` / `// FIXME` en code de prod
- [ ] Pas de god-component Svelte > 300 LOC
- [ ] `data-testid` sur tout élément interactif si UI

### Documentation

- [ ] OpenAPI mis à jour (`docs/api/openapi.json`)
- [ ] Contract-types CI vert (Rust → OpenAPI → TS → svelte-check)
- [ ] ADR ajouté si décision structurelle
- [ ] CHANGELOG.md mis à jour
- [ ] `data-testid` sur tout élément interactif

### Sécurité

- [ ] `cargo audit` vert (pas de CVE high non justifiée)
- [ ] `cargo deny check` vert (pas de violation hexagonale ou license)
- [ ] Migration SQL avec rollback testé
- [ ] Pas de secret en clair (SOPS + age si nouvel `.env.enc`)
- [ ] `gitleaks` vert (vérifié par hook `stop-leak-scan.sh`)

### Conformité métier (si module koprogo)

- [ ] Article CC concerné cité en commentaire de l'enum / de l'invariant
- [ ] PCMN respecté pour mouvements comptables
- [ ] Multi-tenant strict (`WHERE organization_id`)

## Impact écologique (Green IT)

- [ ] Bundle JS : delta `size-limit` ≤ +5 KB par route
- [ ] Latence : P95 endpoint(s) testé(s) < 200 ms
- [ ] Empreinte : `kongruenz_request_co2_grams_estimated` < 1 g/req
- [ ] Dépendance ajoutée : justification (mottainai)

## Co-author IA

- [ ] Cette PR contient du code généré par Claude (ou autre IA)
- [ ] Commits co-authored : `Co-Authored-By: Claude <noreply@anthropic.com>`

## Tier 1 vs Tier 2

- [ ] **Tier 2** : changement local, audit a posteriori suffisant
- [ ] **Tier 1** : changement structurel, validation humaine indispensable
  avant merge (ADR ou modification de `.claude/`, `infrastructure/`,
  `CLAUDE.md`, `Cargo.toml` du workspace, secret)

## Captures (si UI)

<!-- Screenshots avant / après. -->

## Notes de revue

<!-- Points d'attention pour le reviewer, choix non triviaux, alternatives écartées. -->
