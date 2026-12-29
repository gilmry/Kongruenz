# Sécurité — Kongruenz

## Signaler une vulnérabilité

Ne pas ouvrir de ticket public. Écrire au mainteneur par le canal privé du dépôt (avis de sécurité
GitHub, « Report a vulnerability »). Une seule personne tient ce dépôt : chaque
signalement est traité avec diligence, dans les meilleurs délais possibles, sans délai chiffré promis.

## Ce que le dépôt garantit, et comment c'est vérifié

| Garantie | Vérifiée par |
|---|---|
| Aucun secret dans l'arbre ni dans l'historique | gate `plancher` (Gitleaks) |
| Licences, sources et alertes des dépendances triées | gate `plancher` (`cargo deny`, `deny.toml`) |
| Nomenclature des composants livrés | gate `plancher` (SBOM CycloneDX) |
| Le domaine ne dépend d'aucun adaptateur | gate `verify` |
| Chaque règle de sécurité a un test qui la tient | gate `mutants` (mutants déclarés) |

Plan de gestion des vulnérabilités : `docs/conception/03b-plan-vulnerabilites.md`. Modèle de
menaces : `docs/conception/03-architecture.md`.

## Hors du dépôt

Clés de signature réelles, YubiKeys et données réelles : hors de la première tranche. En
développement, les secrets sont des valeurs fictives ; ailleurs, OpenBao ou SOPS.
