# ADR-013 — Matérialisation du contrat API

## Statut

Accepté par le PO (Gilles) le 2026-12-11, sur proposition de l'architecte du 2026-12-10.

## Date

2026-12-10.

## Contexte

Archétype api-first : le contrat est de premier rang et s'écrit en conception, avant le code (skill Foyer `contrat-api`). Lot 3 : un schéma JSON fermé par type.

## Décision proposée

1. Source : `docs/contrat/openapi.yaml` et `docs/contrat/schemas/<type>.<version>.json`, écrits à la main. Le code rejoint le fichier.
2. Runtime : types Rust avec `#[serde(deny_unknown_fields)]` et énumérations fermées ; **pas** de validateur JSON Schema à l'exécution.
3. Tests : un validateur JSON Schema en **dépendance de développement** vérifie que chaque exemple est accepté et chaque contre-exemple refusé, par le schéma et par serde ; chaque route du contrat répond sur le binaire lancé ; chaque réponse est conforme.
4. Pas de génération de spec depuis le code (`utoipa` écarté) ; pas de client généré (aucun frontend interne).
5. Toute rupture du contrat est un point irréversible, validé par l'humain.

## Alternatives écartées

- **Spec générée par `utoipa`** : dépendance de plus, et la source deviendrait le code.
- **Validation JSON Schema au runtime** : dépendance de production pour ce que serde fait déjà.

## Conséquences

Deux représentations (schéma et type Rust) tenues égales par test : la dérive casse la CI, elle ne passe pas en silence.
