# ADR-015 — Mapping branche → environnement pour la tranche

## Statut

Proposé (architecte, 2026-12-10). Non adopté : l'adoption revient à l'humain.

## Date

2026-12-10.

## Contexte

L'ADR-006 pose quatre branches `infra-*` ; la RFC parle de `dev` et `staging`. La tranche n'a qu'un environnement : le cluster local d'un associé.

## Décision proposée

1. Un seul environnement, `local`, alimenté depuis n'importe quel commit poussé dans le registre local (ADR-014).
2. `main` est la branche de référence ; aucun agent n'y fusionne sans acceptation humaine. Le travail se fait sur des branches de story.
3. Ni les branches `infra-*` de l'ADR-006, ni `dev`/`staging` de la RFC ne sont créées. La question est reportée au premier environnement partagé.

## Alternatives écartées

- **Appliquer l'ADR-006** : quatre branches sans quatre environnements, un coût sans preuve.
- **Adopter dev/staging de la RFC** : la RFC est un brouillon ; ce serait l'adopter.

## Conséquences

Pas de contradiction tranchée par un agent : une proposition d'amendement est écrite pour l'humain (architecture § 12).
