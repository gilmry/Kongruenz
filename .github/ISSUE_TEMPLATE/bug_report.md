---
name: Bug Report
about: Signaler un comportement inattendu, une régression, ou une vulnérabilité
title: "[BUG] "
labels: ["bug"]
assignees: ""
---

## Description du bug

<!-- Description claire et concise du comportement observé. -->

## Étapes pour reproduire

1. Aller à...
2. Cliquer sur...
3. Voir l'erreur

## Comportement attendu

<!-- Ce qui devrait se produire selon les invariants Maury / le droit belge / l'ADR concerné. -->

## Comportement actuel

<!-- Ce qui se produit réellement. -->

## Captures / Logs

```
<!-- Logs, stack trace, captures d'écran. -->
```

## Environnement

- **Backend** : Rust __ , PostgreSQL __ , OS __
- **Frontend** : navigateur __ , Node __
- **Branch** : __
- **Commit** : __

## Impact par couche hexagonale

- [ ] **Domain** — invariant métier violé (citer l'article CC belge ou l'ADR concerné)
- [ ] **Application** — use case en erreur
- [ ] **Infrastructure** — adapter secondaire (DB, broker, ...)
- [ ] **Adapter primaire** — HTTP / Tauri / CLI
- [ ] **Frontend** — UI / contract drift / a11y

## Sévérité

- [ ] `bug:critique` — fuite de données, indisponibilité prod, non-conformité légale
- [ ] `bug:majeur` — fonctionnalité métier cassée, contournement nécessaire
- [ ] `bug:mineur` — gêne UX, contournement trivial

## Conformité

- [ ] **Sécurité** (CVE, fuite données, RBAC)
- [ ] **RGPD** (Art. 15-21, consentement)
- [ ] **Droit belge** (CC Livre 3 Art. 3.84+, PCMN)
- [ ] **ISO 27001** (clause concernée : ___ )

## Tests qui auraient dû le détecter

- [ ] Test unitaire `domain` (lequel ?)
- [ ] Test BDD Gherkin (lequel ?)
- [ ] Test E2E (lequel ?)
- [ ] Test `@negative` manquant — à ajouter dans la PR de fix
- [ ] Test `@security` (RBAC) manquant
- [ ] Test `@multitenant` (`WHERE organization_id`) manquant

## Lien ADR / story / issue parent

<!-- ex: refs #123, ADR-005 -->
