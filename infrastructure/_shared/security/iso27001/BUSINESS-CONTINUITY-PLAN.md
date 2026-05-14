# Business Continuity Plan — Kongruenz (clause A.17)

## Statut : Draft

## 1. Objectifs

| Service | RTO | RPO | Disponibilité cible |
|---|---|---|---|
| API Kongruenz | < 15 min | 0 (pas de perte de transaction) | 99,5 % |
| PostgreSQL | < 30 min | < 1 h | 99,9 % |
| MinIO documents | < 1 h | < 24 h | 99 % |
| Monitoring stack | < 1 h | best-effort | 99 % |

## 2. Stratégies de continuité

- **Multi-AZ k3s** : agents répartis sur ≥ 2 zones OVH.
- **PG HA** : Crunchy Data PGO replication synchrone.
- **MinIO cross-region** : replication active.
- **Velero snapshots** : horaire (prod), daily (staging), TTL 30 j.
- **pgbackrest** : WAL streaming + backups full hebdomadaires + diff quotidiens.
- **Git infrastructure** : tout l'IaC est versionné ; reconstruction full < 2 h.

## 3. Tests

- Test de bascule DB : trimestriel.
- Test de restauration Velero : **mensuel** (workflow GHA `restore-test.yml`).
- Exercice de PRA complet : annuel.

TODO : matérialiser les contrats avec OVH (SLA), définir les contacts
secondaires, formaliser le plan de communication client en cas d'indispo > 1 h.
