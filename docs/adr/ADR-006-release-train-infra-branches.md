# ADR-006 — Release-train infra à 4 branches (`infra-*`)

## Statut

Accepté.

## Date

2026-05-14.

## Contexte

L'audit du dépôt ancêtre [KoproGo](https://github.com/gilmry/koprogo) a
mis en lumière un **release-train RFC #466** mis en œuvre par 4 workflows
GHA (`promote-infra-*`, `backsync-infra-prod.yml`) sur 4 branches infra
dédiées. **Cette décision majeure n'est documentée nulle part en ADR**, juste
en commentaires YAML dans les workflows.

Kongruenz adopte la même approche **en la formalisant** en ADR pour qu'elle
soit transmissible.

## Décision

Kongruenz utilise **4 branches infra** :

```
infra-dev → infra-integration → infra-staging → infra-prod
```

Chaque branche correspond à un env. Le flux :

1. **Auto** : push sur `infra-dev` → workflow `promote-infra-dev-to-integration.yml`
   ouvre une PR `infra-dev → infra-integration` (auto-merge si CI verte).
2. **Tag-driven** : pousser un tag `infra-rc-v*` → workflow
   `promote-infra-integration-to-staging.yml` ouvre une PR
   `infra-integration → infra-staging`.
3. **Humain (Tier 1)** : workflow_dispatch `promote-infra-staging-to-prod.yml`
   ouvre la PR `infra-staging → infra-prod`. **Aucune automatisation** ici.
4. **Backsync** : push sur `infra-prod` → workflow `backsync-infra-prod.yml`
   ouvre une matrice de 3 PRs vers `infra-staging`, `infra-integration`,
   `main`. Label `needs-resolution` si conflit.

## Alternatives écartées

- **Branche unique `main` avec tags d'env** — perd la traçabilité Git par
  env, ne sépare pas l'historique de prod du reste.
- **Repo par env** — multiplie les dépôts, complique le partage de
  `_shared/`, augmente le coût de maintenance.
- **GitOps "pure" avec ArgoCD seul (sans branches)** — possible avec
  `ApplicationSet` + kustomize overlays, mais perd la **revue PR explicite**
  entre envs, qui est un contrôle Maury (« gate review »).

## Conséquences

### Positives

- Chaque promotion entre envs = une PR auditable.
- Diffs Terraform/Helm/Kustomize visibles par l'humain avant prod.
- Backsync automatique évite le drift staging/prod.
- Auto-merge pour les promotions sûres (dev → integration) ; humain
  obligatoire pour les promotions sensibles (staging → prod).

### Négatives / risques

- 4 branches à maintenir cohérentes.
- Risque de conflit en backsync → label `needs-resolution` + revue manuelle.
- Coût initial de mise en place des 4 workflows.

### Suivi

- Mesurer le **MTTR de promotion** (temps entre PR auto-créée et merge prod).
- Vérifier que la backsync ferme bien les PRs orphelines.
- ADR à venir : politique de pré-prod (canary, blue-green) avec ArgoCD.

## Référence

- Pattern source : KoproGo `.github/workflows/{promote-infra-*,backsync-infra-prod}.yml`.
- Skill local : `references/devsecops-iac.md` § « Release-train RFC #466 ».
