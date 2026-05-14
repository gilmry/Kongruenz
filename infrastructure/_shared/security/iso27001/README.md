# ISO/IEC 27001:2022 — équivalent Méthode Maury

Ce dossier rassemble les documents du **Système de Management de la Sécurité
de l'Information (SMSI)** au sens ISO/IEC 27001:2022, équivalent appliqué à
Kongruenz. Conformément au Manifeste Maury, **l'infrastructure-as-Code est
soumise au manifeste** : sobriété, sécurité by-design, transparence,
transmissibilité long terme.

## Statut

| Document | Clause | Statut |
|---|---|---|
| [ISMS-SCOPE.md](ISMS-SCOPE.md) | 4.3 | Draft |
| [RISK-ASSESSMENT.md](RISK-ASSESSMENT.md) | 6.1.2 | Draft |
| [ACCESS-CONTROL-POLICY.md](ACCESS-CONTROL-POLICY.md) | A.8.2 / A.8.3 / A.8.5 | Draft |
| [INCIDENT-RESPONSE-PLAN.md](INCIDENT-RESPONSE-PLAN.md) | A.5.24-26 | Draft |
| [BUSINESS-CONTINUITY-PLAN.md](BUSINESS-CONTINUITY-PLAN.md) | A.17 | Draft |
| [PRA.md](PRA.md) | A.17.1 | Draft |
| [GDPR-COMPLIANCE.md](GDPR-COMPLIANCE.md) | A.18.1 | Draft |
| [SECURITY-CONTROLS-MAPPING.md](SECURITY-CONTROLS-MAPPING.md) | Annex A | Draft |

## Calendrier d'audit

| Activité | Fréquence | Propriétaire |
|---|---|---|
| Revue du risk register | trimestrielle | RSSI |
| Test de PRA | semestrielle | SRE Platform |
| Audit interne ISO | annuelle | RSSI |
| Vérification GDPR DPIA | continue | DPO |
| Lynis scan | hebdomadaire (cron) | hardening role |
| AIDE check | quotidien (cron) | hardening role |

## Contact

- **RSSI** : Gilles Maury (UCLouvain Security Officer).
- **DPO** : à désigner.
- **Plateforme SRE** : à désigner.

## Source

Squelette inspiré du dépôt ancêtre [KoproGo](https://github.com/gilmry/koprogo)
(`infrastructure/_shared/security/iso27001/`).
