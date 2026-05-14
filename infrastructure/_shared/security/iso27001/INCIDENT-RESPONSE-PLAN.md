# Incident Response Plan — Kongruenz (clauses A.5.24-26)

## Statut : Draft

## 1. Sévérités

| Niveau | Définition | Délai de réponse | Communication |
|---|---|---|---|
| P1 — Critical | Indisponibilité service prod, fuite de données, ransomware | < 15 min | RSSI + DPO + statut public |
| P2 — High | Dégradation majeure, vulnérabilité exploitable | < 1 h | RSSI |
| P3 — Medium | Anomalie modérée, alerte récurrente | < 4 h | équipe SRE |
| P4 — Low | Mineure, à traiter dans le sprint | < 1 j | ticket |

## 2. Workflow

```
Detection (alerte Alertmanager / report user) ────▶ Triage (sévérité, owner)
       │                                                       │
       ▼                                                       ▼
   Containment ─────▶ Eradication ─────▶ Recovery ─────▶ Post-mortem (blameless)
```

## 3. Outillage

- **Detection** : Alertmanager + Prometheus rules + Sentry (option) + alertes CrowdSec/Suricata.
- **Triage** : briefing automatique via `prepare-incident-context.yml` (workflow GHA).
- **Containment** : runbooks dans `infrastructure/_shared/scripts/pra/`.
- **Communication** : page status (à venir) + email + Slack/Discord webhook.
- **Post-mortem** : template `docs/post-mortems/YYYY-MM-DD-<incident>.md` (blameless).

## 4. SLOs cibles

- Disponibilité API : 99,5 % mensuel (≈ 3h30 d'indispo / mois).
- Temps de réponse P95 : < 200 ms.
- MTTR critical : < 30 min.

TODO : compléter les contacts on-call (rotation), les escalades, les
notifications légales (APD/CNIL sous 72 h en cas de fuite RGPD).
