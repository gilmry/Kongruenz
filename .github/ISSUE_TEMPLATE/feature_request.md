---
name: Feature Request
about: Proposer une nouvelle capacité ou amélioration alignée Méthode Maury
title: "[FEAT] "
labels: ["enhancement"]
assignees: ""
---

## Résumé

<!-- Une phrase qui décrit la capacité demandée. -->

## Motivation

<!-- Pourquoi maintenant ? Quel utilisateur en bénéficie (persona) ? Quel besoin métier ou réglementaire ? Citer l'article de loi / l'ADR / le ticket d'audit qui justifie. -->

## Bounded Context concerné

- [ ] `koprogo` (copropriété belge)
- [ ] `banko` (banque / comptabilité PCMN)
- [ ] `gestudio` (école / ASBL)
- [ ] `taginy` (projet Saïma)
- [ ] `digital-flows` (projet Marc)
- [ ] `kongruenz-kernel` (transverse)
- [ ] Autre : ___

## Solution proposée

<!-- Description de l'approche, en respectant l'Explicit Architecture (Graça). -->

## Alternatives écartées

<!-- Au moins une alternative envisagée et la raison de l'écart. Si la décision est structurelle, ouvrir un ADR. -->

## Impact par couche hexagonale

- [ ] **Domain** — nouveaux agrégats, value objects, invariants, domain events
- [ ] **Application** — nouveaux use cases, ports, commands, queries, application events
- [ ] **Infrastructure** — nouveaux adapters (Postgres, broker, ...)
- [ ] **Adapter primaire** — HTTP / Tauri / CLI nouveaux endpoints
- [ ] **Frontend** — nouveau parcours UI, formulaires, dashboards
- [ ] **IaC** — Terraform, Ansible, Helm, ArgoCD

## Estimation Maury (heures, par couche)

| Couche | Stories | Taille moyenne | Coefficient IA | Heures |
|---|---|---|---|---|
| Backend (domain + API) | __ | S/M/L | ÷3 vs humain | __ |
| Frontend (composants + pages) | __ | S/M/L | ÷1.5 | __ |
| Infrastructure (IaC + CI) | __ | S/M/L | ×1 | __ |
| Tests E2E + BDD | __ | S/M/L | ÷2 | __ |
| **Total** | | | | **__ h** |

Plus **20 % d'émergence** + **10 % stabilisation CI**.

## Tests prévus (Définition de Done)

- [ ] Tests unitaires `domain` à 100 % de branche
- [ ] Tests `@negative` qui casseraient le stub
- [ ] Tests BDD Gherkin en langage ubiquitaire
- [ ] Tests E2E si workflow multi-acteur
- [ ] Tests `@security` (RBAC) sur tous les endpoints
- [ ] Tests `@multitenant` (`WHERE organization_id`)
- [ ] Migration SQL avec rollback testé
- [ ] OpenAPI mis à jour, contract-types CI vert
- [ ] `data-testid` sur tout élément interactif

## RGPD / Sécurité

- [ ] Données personnelles concernées : ___
- [ ] Endpoint `/gdpr/*` impacté ?
- [ ] DPIA nécessaire ?
- [ ] Nouvelle surface d'attaque ? RBAC vérifié ?
- [ ] Logs : pas de PII ?

## Impact écologique (Green IT)

- [ ] Bundle JS : impact estimé sur `size-limit` ?
- [ ] Latence : impact P95 estimé ?
- [ ] Empreinte CO₂ : `kongruenz_request_co2_grams_estimated` impact ?
- [ ] Dépendance ajoutée : justification (mottainai) ?

## Conformité droit belge (si module koprogo)

- [ ] Article(s) CC concerné(s) : ___
- [ ] PCMN comptes concernés : ___
- [ ] Quorum / majorité qualifiée modifiée ?
- [ ] Tantièmes affectés ?

## Mockups / wireframes

<!-- Captures, croquis, ou lien Figma. -->

## Roadmap

- [ ] Jalon 0 — Fondations
- [ ] Jalon 1 — Sécurité & GDPR
- [ ] Jalon 2 — Conformité belge
- [ ] Jalon 3 — Différenciantes
- [ ] Jalon 4 — Automation
- [ ] Jalon 5 — Mobile & API
- [ ] Jalon 6 — PropTech IA
- [ ] Jalon 7 — Platform

## ADR

- [ ] Cette feature nécessite un ADR (décision structurelle)
- [ ] L'ADR sera : `docs/adr/ADR-NNN-<slug>.md`
