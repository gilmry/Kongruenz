---
livrable: plan-vulnerabilites
projet: Kongruenz, première tranche verticale
persona: 03-architecte
version: 0.1
date: 2026-12-10
signature_humaine:
  nom: Gilles
  role: PO
  date: 2026-12-11
statut: VALIDÉ par le PO le 2026-12-11 (« oui »)
---

# Plan de gestion des vulnérabilités : Kongruenz, première tranche

*Rattaché à la couche 7 de `03-architecture.md`. CyFun 2025 : ID.RA-08.1, ID.RA-01.3, ID.RA-06.1 (identifiants seuls).*

## 1. Périmètre

- **Couverts** : crates Rust du workspace et leurs dépendances (`Cargo.lock`), image de conteneur de l'OS associé, charts Helm du socle et de l'OS, manifestes Kustomize et Flux, versions épinglées des briques (OpenBao, Keycloak, CloudNativePG, Garage, Flux).
- **Hors périmètre** : la plateforme de production (Sluis, plus tard) ; les postes des associés ; le cockpit (produit Foyer, son propre plan).
- **Responsable** : Gilles (PO). **Seul porteur** : suppléant à nommer `[à confirmer : un second associé]` ; mesure compensatoire en attendant, les gates bloquants empêchent toute fusion avec un finding critique non trié.

## 2. Identifier

| Source | Mécanisme | Fréquence |
|---|---|---|
| Dépendances Rust | `cargo deny check advisories` (déjà au dépôt) | chaque build + hebdomadaire planifié en local |
| Image de l'OS | analyse de l'image (outil du kit Foyer, gate plancher) | chaque build |
| Briques tierces | versions épinglées ; relecture des avis de sécurité de chaque projet à chaque montée | à chaque montée + mensuel |
| Code | `clippy -D warnings`, `unsafe` interdit ; SAST du kit à l'exigence de jalon | chaque PR |
| Secrets | gate secrets | chaque commit |
| Signalement externe | § 6 | à réception |

## 3. Analyser et évaluer

Atteignable ? Exposé ? Exploité ? (CVSS de départ, EPSS, KEV, atteignabilité). Une faille qui touche la chaîne d'audit, la vérification des jetons ou la signature monte d'un cran : ce sont les preuves sur lesquelles reposent les décisions humaines. Décision tracée : issue pour corriger, ADR daté pour accepter.

## 4. Délais cibles

| Sévérité retenue | Délai |
|---|---|
| Critique ou exploitée activement | 7 jours |
| Haute | 30 jours |
| Moyenne | 90 jours ou prochaine gate review |
| Basse | backlog, gate review |

Réponses : corriger, mitiger, accepter (ADR avec date de réexamen), éviter.

## 5. Communiquer

- Interne : la gate review reprend findings ouverts, acceptations à réexaminer, délais dépassés.
- Utilisateurs : notes de version avec l'identifiant de l'avis.
- CRA : non applicable à la tranche (aucune mise sur le marché, données fictives) ; à réexaminer avant toute distribution à des tiers `[à confirmer par un juriste]`.

## 6. Divulgation coordonnée

`SECURITY.md` à la racine (story habilitante) : signalement privé par la forge (avis de sécurité GitHub du dépôt), jamais une issue publique ; accusé de réception sous 7 jours ; correctif selon § 4 ; crédit au signalant s'il le souhaite.
