# Security Controls Mapping — Kongruenz (Annex A ISO/IEC 27001:2022)

## Statut : Draft

Mapping des contrôles ISO 27001:2022 Annex A vers les contrôles techniques
mis en œuvre dans Kongruenz. Cohérent avec la pratique KoproGo de référence.

## A.5 — Contrôles organisationnels

| Contrôle | Mise en œuvre Kongruenz |
|---|---|
| A.5.1 Politiques sécurité | Ce dossier + CODE_OF_CONDUCT.md + CONTRIBUTING.md |
| A.5.2 Rôles et responsabilités | ACCESS-CONTROL-POLICY.md |
| A.5.7 Threat intelligence | CrowdSec community, GitHub Security Advisories, RustSec |
| A.5.10 Acceptable use | CODE_OF_CONDUCT.md |
| A.5.23 Information security for cloud | OVH DPA + ce dossier |
| A.5.24-26 Incident response | INCIDENT-RESPONSE-PLAN.md |
| A.5.30 ICT readiness for business continuity | BUSINESS-CONTINUITY-PLAN.md + PRA.md |

## A.6 — Contrôles relatifs aux personnes

| Contrôle | Mise en œuvre |
|---|---|
| A.6.1 Screening | Procédure d'embauche freelance (NDA, vérification identité) |
| A.6.3 Awareness, education, training | TODO : formation annuelle sécurité |

## A.7 — Contrôles physiques

Délégué à OVH (datacenter Tier III/IV, certifications PCI-DSS, ISO 27001).

## A.8 — Contrôles technologiques

| Contrôle | Mise en œuvre |
|---|---|
| A.8.1 User endpoint devices | Hors-scope (BYOD avec MDM recommandé) |
| A.8.2 Privileged access rights | ACCESS-CONTROL-POLICY.md — TOTP + RBAC |
| A.8.3 Information access restriction | RBAC applicatif, RLS PostgreSQL |
| A.8.5 Secure authentication | bcrypt + JWT + refresh tokens + TOTP |
| A.8.6 Capacity management | Prometheus alerts CPU/RAM/disk |
| A.8.7 Protection against malware | rkhunter + AIDE + ClamAV (option) |
| A.8.8 Vulnerability management | cargo audit + npm audit + dependency-review + Trivy images |
| A.8.9 Configuration management | IaC Git + ArgoCD + ADR |
| A.8.10 Information deletion | GDPR-COMPLIANCE.md — endpoint `/erase` |
| A.8.11 Data masking | Hors-scope (pas de prod data en dev) |
| A.8.12 DLP | Logs structurés sans PII |
| A.8.13 Information backup | PRA.md (multi-couche) |
| A.8.14 Redundancy | k3s multi-AZ + PG HA + MinIO replication |
| A.8.15 Logging | Loki + audit trail applicatif append-only |
| A.8.16 Monitoring | Prometheus + Grafana + Alertmanager (16 alertes baseline) |
| A.8.17 Clock synchronization | NTP via chrony |
| A.8.21 Network security | UFW + Suricata IDS + CrowdSec WAF + sec groups Terraform |
| A.8.22 Segregation of networks | OpenStack networks par env + namespaces K8s |
| A.8.23 Web filtering | Hors-scope (pas de proxy sortant imposé) |
| A.8.24 Cryptography | TLS 1.3, AES-256-GCM, ED25519, Argon2id (passwords) |
| A.8.26 Application security requirements | OWASP Top 10 checklist par PR |
| A.8.27 Secure system architecture | Explicit Architecture (Graça) + ADR |
| A.8.28 Secure coding | Lints workspace (unsafe_code = forbid, clippy pedantic) |
| A.8.29 Security testing in development | cargo test + BDD + audit + deny + Trivy |
| A.8.30 Outsourced development | Hors-scope (pas de sous-traitance dev) |
| A.8.31 Separation dev/test/prod | 4 envs distincts (dev / integration / staging / prod) |
| A.8.32 Change management | PR + revue + CI verte + ADR si structurel |
| A.8.33 Test information | Données synthétiques (faker) — jamais de prod data |

TODO : compléter au fur et à mesure de la mise en production.
