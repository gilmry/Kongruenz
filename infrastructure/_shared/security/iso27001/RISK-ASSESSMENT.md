# Risk Assessment — Kongruenz (clause 6.1.2 ISO/IEC 27001:2022)

## Statut : Draft

## 1. Méthode

Matrice qualitative **4×4** : Probabilité (1=rare, 4=quasi-certain) × Impact
(1=négligeable, 4=catastrophique). Score = P × I. Seuil de traitement : ≥ 6.

## 2. Risk Register

| Id | Risque | P | I | Score | Contrôles |
|---|---|---|---|---|---|
| R01 | Injection SQL | 2 | 4 | 8 | `sqlx::query_as!` typé compile-time, prepared statements, lints clippy |
| R02 | Fuite de données personnelles (RGPD) | 2 | 4 | 8 | LUKS, RBAC strict, audit trail, endpoints `/gdpr/*` |
| R03 | DDoS volumétrique | 3 | 3 | 9 | Traefik rate-limit, CrowdSec, Cloudflare (option) |
| R04 | Ransomware sur backups | 1 | 4 | 4 | GPG chiffrement asymétrique, immutabilité S3 Object Lock |
| R05 | Compromission JWT signing key | 1 | 4 | 4 | Rotation Vault, audit logs, alertes Alertmanager |
| R06 | Supply-chain attack (cargo) | 2 | 3 | 6 | `cargo audit` CI, `cargo deny` licenses+advisories, lockfile commité |
| R07 | Compromission compte admin | 2 | 4 | 8 | TOTP obligatoire, SSO OIDC, audit trail, alertes login anormal |
| R08 | Perte disponibilité < SLA | 2 | 3 | 6 | Multi-AZ k3s, Velero, pgbackrest, PRA testé mensuellement |
| R09 | Non-conformité juridique (Code civil belge mal codé) | 1 | 4 | 4 | Tests BDD sur invariants légaux, gate review trimestrielle |
| R10 | Dépendance abandonnée (crate non maintenu) | 2 | 2 | 4 | `cargo audit` informational_warnings = ["unmaintained"] |

## 3. Plan de traitement

Chaque ligne du registre fait l'objet d'un ticket dans l'issue tracker.

TODO : compléter au fil de la mise en production. Réviser **trimestriellement**.
