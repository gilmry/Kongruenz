# ADR-003 — Éclatement de KoproGo en bounded contexts

## Statut

Accepté, puis **Remplacé en partie** (décision du PO, 2026-12-12) : les modules d'exemple qu'il nomme (koprogo, banko, gestudio, taginy, digital-flows) ont été retirés du dépôt le 2026-12-12 (`docs/conception/inventaire-modules-retires.md`). Le principe d'éclatement en contextes délimités tient ; la liste des contextes ne vaut plus que pour l'histoire du squelette. Les OS de la tranche (rôle d'associé) suivent ADR-018 et la story 0.3.

## Date

2026-05-14.

## Contexte

L'audit du dépôt ancêtre <https://github.com/gilmry/koprogo> (Rust, AGPL-3.0,
1031+ commits, 110000+ lignes) a mis en évidence un **crate unique
monolithique** : `backend/src/domain/entities/` regroupe **plus de 60 entités
à plat** (Buildings, Owners, Meetings, Votes, JournalEntries, ChargeDistributions,
IoT readings, GDPR exports, Achievements, etc.).

Cette organisation, légitime au démarrage d'un projet seul, devient un frein
quand :

- l'écosystème accueille plusieurs porteurs (Saïma, Marc, Amandine) ;
- on souhaite extraire un domaine en service indépendant ;
- on veut réutiliser un module (Banko, Gestudio) dans une autre application.

KoproGo n'a pas non plus de séparation `Component` ou `Module` au sens de
l'Explicit Architecture (Graça) — la hiérarchie de fichiers ne porte aucune
information de bounded context.

## Décision

Kongruenz **éclate** le périmètre de KoproGo en **bounded contexts explicites**,
matérialisés par des crates Rust distincts :

```
modules/<module>/
├── <module>-domain
├── <module>-application
└── <module>-infrastructure
```

Bounded contexts identifiés pour démarrer (depuis les 60 entités KoproGo) :

| Module | Bounded contexts portés |
|---|---|
| `koprogo` | Buildings, Governance (AG/votes), Board, Operations, Notifications |
| `banko` | Accounting (PCMN), Payments, Budgets, Charge distribution |
| `gestudio` | Courses, Members, Bookings (école/ASBL) |
| `taginy` | Projet de Saïma (à briefer TOGAF Phase A) |
| `digital-flows` | Projet de Marc (à briefer TOGAF Phase A) |

Les concepts **transverses** (`Page`, `Money`, `EmailAddress`, `Language`,
`TranslationKey`, `Clock`, `EventEnvelope`, `CommandBus`, `QueryBus`,
`Repository`, `EventStore`) montent dans **`kongruenz-kernel`**.

Les concepts **métier-spécifiques** (MajorityType, PCMN, EtatDate, Quote
loi belge 3-devis, Owner ≠ User) **restent locaux** au module.

## Alternatives écartées

1. **Garder un seul crate** — propage la dette KoproGo : pas de découplage
   compilation, pas de microservice possible, pas de réutilisation modulaire.
2. **Cargo workspace plat** (un crate par entité) — explosion du nombre de
   crates, mauvais ratio cohésion/couplage.
3. **Workspace par couche** (`domain/`, `application/`, `infrastructure/`
   chacun comme un crate géant) — perpétue le couplage entre tous les
   contextes au sein d'une même couche.

## Conséquences

### Positives

- Compilation incrémentale plus rapide (Cargo détecte les sous-graphes).
- Garde-fou architectural : `koprogo-domain` ne **peut pas** importer
  `banko-domain` (la dépendance n'est pas déclarée → ne compile pas).
- Extraction en microservice triviale : un module + ses adapters + un
  `main.rs` qui instancie le `MessageBrokerEventBus`.
- Onboarding facilité : un nouveau contributeur peut se concentrer sur un
  module sans charger 60 entités sans rapport.
- Migration incrémentale depuis KoproGo : on importe un agrégat à la fois.

### Négatives / risques

- Coût initial du scaffold (18 crates au démarrage).
- Discipline du Shared Kernel : chaque ajout doit être justifié par un
  besoin ≥ 2 modules réels (pas hypothétiques).
- Risque de "module-fatigue" si on multiplie sans raison — règle YAGNI :
  on ajoute un module quand on a un porteur identifié.

### Suivi

- À la première gate review trimestrielle (planifiée 2026-08-14) :
  vérifier que le `kongruenz-kernel` n'a pas dévié en fourre-tout.
- Mesurer le temps de `cargo check --workspace` à incrément de PR.
- Migration KoproGo → `modules/koprogo/` : à organiser en jalons de
  capacités, agrégat par agrégat (Building → Meeting/Vote/Resolution →
  Owner/Unit → Expense/ChargeDistribution → …).

## Référence

- Manifeste Maury : <https://github.com/gilmry/manifest>.
- Explicit Architecture (Graça) : `references/explicit-architecture.md` du
  skill `methode-maury`.
- Audit KoproGo : mémoire projet `feedback_koprogo_lessons.md`.
