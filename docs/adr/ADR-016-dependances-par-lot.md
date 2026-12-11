# ADR-016 — Dépendances nouvelles, une par lot

## Statut

Accepté par le PO (Gilles) le 2026-12-11, sur proposition de l'architecte du 2026-12-10. Réponse du PO : « actix pas axum » : les dépendances sont acceptées, `actix-web` remplace `axum` comme serveur HTTP.

## Date

2026-12-10.

## Contexte

Règle de la lettre : aucune dépendance sans qu'un lot l'exige, et arrêt pour demander devant toute dépendance nouvelle.

## Décision proposée

| Dépendance | Portée | Lot qui l'exige | Pourquoi pas sans |
|---|---|---|---|
| `ed25519-dalek` | production | lot 2 (signature, clé locale de dev, vérification) | pas de primitive de signature dans le workspace |
| `jsonwebtoken` | production | lot 4 (vérifier la signature RS256 du jeton) | réécrire la vérification JWT serait plus risqué |
| `actix-web` | production | OS déployé et vue (point d'entrée HTTP) | aucun serveur HTTP au workspace |
| `reqwest` (rustls) | production | lots 2 et 4 (OpenBao transit, JWKS Keycloak) | aucun client HTTP au workspace |
| `base64` | production | lot 2 (format des signatures d'OpenBao) | déjà tirée par `jsonwebtoken` |
| `jsonschema` | développement seulement | lot 3 (tests des schémas fermés) | runtime : serde suffit (ADR-013) |

Déjà au workspace et réutilisées : `sqlx`, `sha2`, `serde`, `serde_json`, `serde_yaml`, `tokio`, `uuid`, `chrono`, `proptest`, `thiserror`.

Écartées : `tracing` (journaux : `eprintln!` structuré suffit à la tranche), `utoipa`, toute bibliothèque OpenTelemetry. Versions épinglées dans `Cargo.lock`, licences vérifiées par `cargo deny`.

## Alternatives écartées

- **Moins de dépendances** : écrire soi-même la vérification JWT ou Ed25519 ; contraire à la sécurité.

## Conséquences

Chaque ajout futur cite son lot dans ce tableau ou dans un nouvel ADR.
