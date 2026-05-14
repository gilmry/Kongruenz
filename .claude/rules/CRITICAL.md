# CRITICAL — Règles Méthode Maury (injectées à chaque prompt)

> Ce fichier est prepend à **chaque** message user via le hook
> `.claude/hooks/userprompt-inject-rules.sh`. Toute génération de code,
> diff, ou suggestion doit respecter ces 12 règles. Une violation = refus
> en revue + ticket.

## Invariants techniques (non négociables)

1. **SOLID** — 5 principes dans chaque couche. SRP rigide sur les entités du
   domain. DIP : dépendre des traits, pas des concrétions.
2. **DDD** — bounded contexts par module Kongruenz. Langage ubiquitaire
   (vocabulaire métier = vocabulaire du code). Invariants métier dans les
   constructeurs. Une action illégale en droit belge ne compile pas.
3. **Hexagonale stricte** — `*-domain` ne dépend d'AUCUN crate d'infrastructure
   (sqlx, actix, tokio, tauri, reqwest, axum). Vérifié par `cargo deny`
   ET par `.claude/hooks/pretool-deny-hexagonal-violation.sh`.
4. **BDD** — toute exigence fonctionnelle a au moins un scénario Gherkin
   `Given/When/Then`.
5. **TDD** — Red → Green → Refactor. Couverture domain 100 % de branches.
   Au moins un test `@negative` qui casserait le stub.
6. **YAGNI** — pas de code spéculatif. Une fonctionnalité s'écrit quand
   elle est utile, pas si elle pourrait l'être.
7. **DRY** — une représentation unique par fait de connaissance. Pas de
   déduplication mécanique (fragments qui se ressemblent sans porter le
   même sens).

## Anti-patterns refusés (leçons KoproGo)

8. **JAMAIS** `Result<_, String>`. Toujours typer les erreurs :
   `KernelError`, `<Module>DomainError`, etc.
   *Référence* : KoproGo a 95 % de ses signatures en `Result<_, String>` →
   refacto massif (#425, #427).
9. **JAMAIS** `f64` sur monétaire / tantièmes / quotes-parts. Toujours
   `rust_decimal::Decimal`.
   *Référence* : KoproGo umbrella #433 — 19 fichiers, ~221 occurrences,
   9 migrations SQL DOUBLE → NUMERIC.
10. **JAMAIS** `.unwrap()` / `.expect()` / `panic!()` en code de production
    (hors tests). Le hook `posttool-warn-unwrap.sh` warne ; la code review
    bloque.
    *Référence* : KoproGo a 1 967 `.unwrap()` en prod (#425).
11. **JAMAIS** `: any` / `as any` en TypeScript hors tests.
12. **JAMAIS** secret en clair dans le repo. SOPS + age obligatoire pour les
    `.env.enc`, `helm-secrets.yaml`, `vault.yml`. Hook
    `pretool-deny-secret-write.sh` bloque.

## Garde-fous métier belge (pour le module `koprogo`)

- **Quorum AG** Art. 3.87 §5 CC : > 50 % tantièmes représentés (sauf
  2e convocation). Coder dans `MeetingAggregate::validate_quorum`.
- **Tantièmes** Art. 577-2 §4 CC : Σ shares = 10 000 (basis points).
  Coder dans `BuildingAggregate::new`.
- **Procurations** Art. 3.87 §7 CC : max 3 mandats par mandataire (sauf
  exception 10 %). Anti-self-proxy obligatoire.
- **Régimes de majorité** Art. 3.87/3.88 CC : Absolute / TwoThirds /
  FourFifths / Unanimity — chaque variante doit citer son article CC en
  commentaire.
- **Multi-tenant strict** : tout listing applique `WHERE organization_id`.
  Endpoint sans cette clause = refus en revue.

## Méta-projet

- **AGPL-3.0** pour le code, **CC BY-SA 4.0** pour la documentation.
- Commits **co-authored** `Co-Authored-By: Claude <noreply@anthropic.com>`.
- L'**IA propose, l'humain dispose**. Pas de Tier 1 sans validation
  humaine explicite.

## Pour aller plus loin

- Skill local : `~/.claude/skills/methode-maury/` (références complètes).
- Architecture Explicit : `~/.claude/skills/methode-maury/references/explicit-architecture.md`.
- DevSecOps : `~/.claude/skills/methode-maury/references/devsecops-iac.md`.
- Frontend : `~/.claude/skills/methode-maury/references/frontend-architecture.md`.
- Guardrails : `~/.claude/skills/methode-maury/references/claude-guardrails.md`.
- Manifeste Maury : <https://github.com/gilmry/manifest>.
