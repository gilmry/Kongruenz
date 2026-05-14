# ADR-001 — Pourquoi Kongruenz et pas un fork d'Odoo

## Statut

Accepté.

## Date

2026-05-14.

## Contexte

L'audit du code d'Odoo a révélé un ERP **monolithique**, écrit principalement en
Python, à la complexité conceptuelle élevée, dont la cohérence interne dépend
de conventions implicites et d'une couche ORM massive. Le coût d'entretien sur
30 ans, l'empreinte d'exécution, et la difficulté de transmissibilité à des
équipes francophones de taille modeste (ASBL, copropriétés, écoles) sont jugés
**incompatibles** avec les principes du [Manifeste Maury](https://github.com/gilmry/manifest)
(sobriété, durabilité, transmissibilité).

Trois options ont été pesées :

1. **Forker Odoo** et l'amaigrir.
2. **Adopter ERPNext / Tryton** (ERP open source alternatifs).
3. **Construire un écosystème modulaire** à partir d'applications métier autonomes.

## Décision

**Construire Kongruenz** : un écosystème modulaire Rust, où chaque application
métier est un **bounded context autonome** partageant un **Shared Kernel frugal**.

Le projet rejette le paradigme « ERP unifié » au profit d'« applications
métier spécialisées, interopérables par événements ».

## Alternatives écartées

- **Fork Odoo** — l'amaigrir suppose un effort de refonte qui équivaut à une
  réécriture, sans bénéfice de fondations propres.
- **ERPNext / Tryton** — souffrent de problèmes structurels comparables
  (Python interprété, couplage fort, transmissibilité longue dans une équipe
  francophone non-spécialisée).
- **Module-par-module dans plusieurs repos** — perdrait la cohérence du
  Shared Kernel et compliquerait les refactorings transverses.

## Conséquences

### Positives

- Sobriété et performance Rust (mémoire, CPU, CO₂).
- Architecture explicite (Hexagonale + DDD + CQRS) dès le jour 1.
- Transmissibilité long terme (Rust stabilité, AGPL-3.0 transparence).
- Adaptation au droit local (Belge pour Koprogo/Banko/Gestudio, Tunisien pour BANKO historique).
- Capacité de passer en microservices sans réécriture du métier.
- Compatible web et desktop/mobile (Tauri) avec un même cœur.

### Négatives / risques

- Pas de fonctionnalité « out of the box » à comparer à Odoo : tout est à écrire.
- Courbe d'apprentissage Rust pour les contributeurs non-rustacés.
- Frugalité du Shared Kernel = discipline permanente (chaque ajout requiert un ADR).

### Suivi

- Gate review à chaque jalon de capacités.
- Mesures Green IT par module (P95, CO₂/req, RAM, CPU) — référence KoproGo
  comme baseline.
- Première brique : Koprogo (parité fonctionnelle minimale avec la branche
  KoproGo historique → migration prévue).
