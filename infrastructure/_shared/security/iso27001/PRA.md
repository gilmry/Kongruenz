# Plan de Reprise d'Activité — Kongruenz (clause A.17.1)

## Statut : Draft

## 1. Cibles

- **RTO** (Recovery Time Objective) : < 1 h pour la couche applicative complète.
- **RPO** (Recovery Point Objective) : < 1 h prod, < 24 h staging.
- **MTTR** (Mean Time To Recover) : < 30 min pour les incidents P1.

## 2. Stratégie de backup (alignée Méthode Maury)

| Composant | Méthode | Fréquence | Rétention | Chiffrement |
|---|---|---|---|---|
| PG (K8s) | pgbackrest | WAL continu + full hebdo + diff quotidien | 30 j | TLS + at-rest |
| Volumes K8s | Velero snapshots | Horaire prod / daily staging | 7 j / 30 j | Backend-dépendant |
| MinIO docs | Replication cross-region | continue | 90 j | Server-side |
| VPS PG dump | `pg_dump\|gzip\|gpg\|s3cmd` | Daily 02:00 | 30 j | **GPG asymétrique** |
| Config | Git | continue | illimité | TLS in-transit |

## 3. Scénarios de sinistre

| Scénario | Probabilité | Stratégie |
|---|---|---|
| S1 — Crash node K3s agent | élevée | Auto-recovery k3s, < 5 min |
| S2 — Crash node K3s master | moyenne | Bascule HA + restauration etcd < 30 min |
| S3 — Corruption PG | faible | pgbackrest PITR < 30 min |
| S4 — Perte zone OVH | rare | Bascule multi-AZ + Velero restore < 1 h |
| S5 — Ransomware sur infrastructure | rare | Restoration depuis backups GPG offline < 4 h |

## 4. Scripts PRA

- `infrastructure/_shared/scripts/pra/failover-database.sh`
- `infrastructure/_shared/scripts/pra/full-restore.sh`
- `infrastructure/_shared/scripts/pra/restore-namespace.sh`

## 5. Test de restauration

**Mensuel** : workflow GHA `restore-test.yml` restaure un snapshot Velero
dans un namespace éphémère et vérifie l'intégrité d'une table PG. **Critère
de succès** : nombre de lignes attendu ± 0.

TODO : automatiser le test de restauration end-to-end avec mesure réelle du RTO.
