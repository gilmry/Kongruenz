# ADR-007 — Logs : Loki seul (pas de cohabitation Elasticsearch)

## Statut

Accepté.

## Date

2026-05-14.

## Contexte

L'audit du dépôt ancêtre KoproGo a révélé une **cohabitation Loki +
Elasticsearch** côté logs : `_shared/helm/monitoring/values.yaml` instancie
les deux stacks, sans qu'aucun document ne tranche le choix. Conséquences :

- Double indexation des mêmes logs (coût stockage doublé).
- Double interface (Grafana Loki vs Kibana) — fragmentation des recherches.
- Double maintenance (ES JVM tuning, snapshots, ILM policies).

Le Manifeste Maury impose la **sobriété** : on n'empile pas deux solutions
pour le même besoin.

## Décision

Kongruenz utilise **Loki seul** pour les logs, et **uniquement** :

- **Promtail** (VPS) ou **Loki Push API** depuis `tracing-actix-web`
  (K8s) comme agents d'expédition.
- **Loki** comme indexeur et stockage (compaction + S3 backend).
- **Grafana** comme interface de recherche (LogQL).
- **Loki Ruler** pour les alertes basées sur les logs (équivalent ElastAlert).

**Elasticsearch + Kibana + Filebeat ne sont pas installés** par défaut. Ils
peuvent être ajoutés ultérieurement si un cas d'usage **clair et documenté**
le justifie (full-text recherche complexe sur de gros corpus PDF/texte par
exemple) — par un ADR séparé.

## Alternatives écartées

- **Elasticsearch seul** — JVM lourde, plus coûteux, complexité ILM.
- **Cohabitation Loki + ES** (status quo KoproGo) — anti-pattern, viole la
  sobriété Maury.
- **Splunk / Datadog / SaaS payant** — coût + dépendance vendor + données
  hors UE pour la plupart.

## Conséquences

### Positives

- Stack monitoring **plus légère** (~ 40 % de RAM en moins vs avec ES).
- Un seul langage de recherche (LogQL) à apprendre.
- Cohérence Grafana pour métriques + logs (une UI).
- Coût stockage objet (S3) plutôt que disques performants (ES).

### Négatives / risques

- Recherche full-text moins puissante que Lucene (acceptable pour des logs
  applicatifs structurés JSON ; pas acceptable pour rechercher dans des
  documents PDF métier — mais ce n'est pas le rôle d'un système de logs).
- Tooling Loki moins mature historiquement (mais stable en 2026).

### Suivi

- Si le besoin full-text avancé apparaît : créer un ADR-NNN qui ouvre la
  porte à Elasticsearch sur un **périmètre limité** (ex : indexation des
  documents joints aux ticketing, pas des logs système).
- Surveiller les coûts S3 Loki vs disques ES (benchmark à 6 mois).
