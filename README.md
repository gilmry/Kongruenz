# Kongruenz

> Le système nerveux vérifiable d'une coopérative : une intention descend, un fait remonte, et
> chaque décision laisse une preuve que personne ne peut retoucher sans être vu.

**Auteur** : Gilles Maury (UCLouvain — Security Officer & IT Support Ambassador ; en parallèle
Freelance Software Craftsman / Fractional CTO / Senior Staff Engineer / Solution Architect).
**Licence** : [AGPL-3.0-or-later](LICENSE).
**Référence** : [Manifeste Maury](https://github.com/gilmry/manifest), appliqué à
l'[Explicit Architecture](https://herbertograca.com/2017/11/16/explicit-architecture-01-ddd-hexagonal-onion-clean-cqrs-how-i-put-it-all-together/)
d'Herberto Graça.

## La vision

Kongruenz est né d'un audit du code d'Odoo et du refus d'un gros ERP monolithique. À la place : des
applications métier spécialisées, sobres et bien architecturées, qui partagent un noyau minimal
([ADR-001](docs/adr/ADR-001-pourquoi-kongruenz-et-pas-odoo.md)).

Il est devenu l'**exosquelette de communication d'une coopérative** (une SARL au régime SCOP qui fait
CAE, en France) et le **kit coopératif de [Foyer](https://github.com/gilmry/foyer)**, le cadre qui
pilote des agents de développement.

Le problème qu'il résout : une décision entre associés (proposer, consentir, objecter, signaler un
conflit) ne laisse aujourd'hui aucune trace vérifiable. On ne sait pas qui l'a émise, ni si elle a
été modifiée, et on ne peut pas la rejouer. Kongruenz donne à chaque décision :

- un **émetteur prouvé** : un jeton court, émis par Keycloak, avec un rôle et une portée ;
- une **forme fermée** : un schéma par type de message, sans champ de texte libre ;
- une **preuve opposable** : une entrée chaînée et signée (moteur transit d'OpenBao), qu'un
  administrateur ne peut pas réécrire sans que la vérification échoue ;
- une **vue** qui la montre, reconstruite à partir des faits.

### Les principes

- **Un agent propose, il ne consent jamais seul.** Un acte porté par le jeton d'un agent reste une
  proposition ; seul un humain nommé, avec son propre jeton, la transforme en acte, et son nom entre
  dans l'audit.
- **Ce qui lit du texte libre n'a aucun droit d'action, et ce qui agit ne lit pas de texte libre.**
- **Pas de centre caché.** La ligne de commande, le cockpit et un agent sont des adaptateurs
  primaires qui déposent les mêmes commandes. Aucun ne passe par un chemin privilégié.
- **Les droits ne voyagent pas dans le message**, seulement l'identifiant du jeton : ils sont
  revérifiés à chaque acte ([ADR-012](docs/adr/ADR-012-droits-par-identifiant-de-jeton.md)).
- **Transparence avant confidentialité** : la chaîne se vérifie par n'importe qui, le contenu peut
  être chiffré.
- **Tout se reconstruit depuis Git** et un kit de reprise : deux associés, deux machines
  interchangeables, aucune machine indispensable.
- **Le poste de développement est la graine fractale** de la production : la même chose en petit,
  avec les mêmes règles, du k3d sur un portable jusqu'à une grappe K3s.
- **Ce qui n'est pas prouvé est écrit comme tel.** Chaque affirmation non vérifiée porte une marque,
  et un gate refuse une marque absente de l'inventaire.
- **Sobriété et transmissibilité** : Mottainai, sept générations de responsabilité.

### Comment ça marche

```
   humain, agent, cockpit, CLI                         (adaptateurs primaires)
              │ commande signée par son jeton
              ▼
   bus de commandes ──► cas d'usage ──► domaine pur ──► fait
                                                       │
              ┌────────────────────────────────────────┘
              ▼
   audit chaîné et signé (PostgreSQL)  ──►  bus d'événements  ──►  vues, abonnés
```

Le noyau (`crates/kongruenz-kernel`) porte trois bus : commandes, requêtes, événements. Les messages
sont écrits comme s'ils devaient voyager dès le monolithe : enveloppe complète (acteur, rôle, jeton,
trace, causalité), charge sérialisée, traitement tolérant aux doublons et aux retards. Le bus est en
mémoire aujourd'hui ; son interface est prête pour un broker.

Deux chaînes ne se mélangent pas : l'administrative (ADCON) et l'opérationnelle (OPCON). On ne passe
de l'une à l'autre que par une décision humaine, tracée.

Chaque rôle ou entité est un **OS** : un domaine pur, ses cas d'usage, ses adaptateurs. On n'en crée
un que quand un cas d'usage réel le demande. Le premier est l'OS d'associé (`modules/associe`).

## Ce qui est prouvé aujourd'hui

La **première tranche verticale** est terminée. Ses critères de fini viennent de la
[lettre de mission](docs/lettre-de-mission.md), et chacun s'objective par un test ou par la sortie
d'une commande datée.

| Critère | Preuve |
|---|---|
| Une chaîne d'audit altérée est détectée, à la bonne version | tests du noyau et de l'adaptateur PostgreSQL |
| Un événement sans signature valide, un jeton expiré ou hors portée n'agit pas | gates `unit`, `services` |
| Un flux réseau non déclaré entre espaces de noms échoue | gate `terrain`, dans une vraie grappe |
| Un OS qui affaiblit le socle Helm est refusé | gate `rendu` |
| Un message dupliqué ou en retard ne produit pas deux effets | tests des cas d'usage |
| Le passage d'une chaîne à l'autre attend une décision humaine nommée | flux 1 à 5 rejoués contre l'OS livré |
| La tranche se reconstruit depuis Git, base et OpenBao restaurés depuis leur sauvegarde | gate `reconstruction` : destruction complète, puis restauration au dernier état et à un instant donné |
| Aucun secret ni donnée personnelle dans le dépôt, les journaux, les événements | gates `plancher` (Gitleaks) et journaux propres |
| Tout ce qui n'est pas vérifié est marqué | gate `a-confirmer` |

**Limites assumées**, écrites au [registre](PROJET.md) :

- les données sont **fictives**, et aucune règle de droit n'est codée tant qu'un juriste ou une
  fédération n'a pas validé le glossaire du domaine ;
- tout tourne sur un poste : les zones sont des espaces de noms d'une même grappe, qui isolent des
  charges, pas des administrateurs ;
- les sauvegardes sortent de la grappe, mais pas encore du poste
  ([ADR-020](docs/adr/ADR-020-sauvegardes-hors-de-la-grappe.md)) : la perte du poste lui-même n'est
  pas couverte avant la marche M.2 ;
- la reconstruction reste à rejouer par les associés sur leurs machines de 16 et 32 Go.

## Feuille de route

Chaque étape s'ouvre sur un **événement**, jamais sur une date
([feuille de route](docs/pilotage/feuille-de-route.md)).

| Étape | Contenu | État |
|---|---|---|
| 1. Tranche | noyau, audit, OS d'associé dans une grappe k3d, reconstruction | ✅ terminée |
| 2. Sluis Lite | déploiement consenti : un agent demande, un humain autorise, Flux applique, l'audit le prouve ([ADR-019](docs/adr/ADR-019-sluis-lite-deploiement-consenti.md)) | 🟡 en cours |
| 3. M.2 | le même paquet sur un VPS, en données fictives (répétition) | ouverte |
| 4. M.3 | K3s natif, un nœud, clés de production | au premier revenu |
| 5. M.4 | grappe K3s, haute disponibilité | avec la croissance |

Un **axe sécurité** (S.1 à S.11) court le long de ces étapes : durcissement de la grappe, journaux
d'audit hors de portée, détection et isolation d'intrusion (Falco, Tetragon), gel forensique par l'API
Checkpoint, runbooks générés et registre des violations, signalement préparé, dossier de diligence
généré.
C'est ce qui permet de répondre à un auditeur, et de notifier une violation à l'autorité de contrôle
dans les 72 heures (RGPD, articles 32 et 33).

## Le dépôt

```
crates/                 noyau et adaptateurs transverses
  kongruenz-kernel        bus, enveloppe, audit chaîné, droits (pur)
  kongruenz-contrat       types Rust du contrat
  kongruenz-postgres      journal d'audit et vues
  kongruenz-openbao       signature (transit)
  kongruenz-keycloak      vérification des jetons
  kongruenz-memoire, kongruenz-event-bus-inmemory, kongruenz-test-support
modules/associe/        OS d'associé : domaine, cas d'usage, HTTP, PostgreSQL
apps/kongruenz-monolith binaire de la tranche
docs/contrat/           contrat d'API matérialisé (OpenAPI et schémas, ADR-013)
deploiement/            terrain : Kustomize (plomberie, zones), Helm (OS, socle commun), k3d
harness/                les gates, la livraison locale, la reconstruction
docs/adr/               les décisions (ADR-001 à ADR-020)
docs/conception/        brief, PRD, architecture, épopées et stories
docs/vivante/           scénarios liés à des tests (documentation vivante)
PROJET.md               registre d'état du pilote Foyer : où on en est, ce qui attend une décision
```

Architecture détaillée : [docs/architecture.md](docs/architecture.md) et
[docs/conception/03-architecture.md](docs/conception/03-architecture.md).

## Démarrer

Prérequis : Rust 1.89 (`rust-toolchain.toml`), et pour les gates lourds Docker, k3d, kubectl, Helm,
Flux, age et sops. Les commandes exactes et leurs dépendances sont dans [AGENTS.md](AGENTS.md).

```bash
cargo build --workspace
cargo test --workspace

bash harness/ci.sh                        # tous les gates sans grappe : verify, plancher, lint,
                                          # unit, contrat, mutants, rendu, harnais…
KONGRUENZ_TERRAIN=1 bash harness/ci.sh    # ajoute le gate terrain (une grappe k3d)

bash harness/livrer-local.sh              # lève la grappe locale et y livre l'OS
bash harness/livrer-local.sh --etat       # où en est la livraison
```

Un gate est une commande dont le code de sortie dit vert (0) ou rouge. Ce sont les mêmes commandes en
local et en CI.

## Contribuer

Le projet est piloté par [Foyer](https://github.com/gilmry/foyer) : une branche par story, des tests
rouge, vert, bleu, des mutants déclarés qui prouvent que chaque test sait échouer, et aucune fusion
sur `main` sans gates verts et sans acceptation humaine. Une décision structurante s'écrit en ADR. Un
agent qui travaille sur ce dépôt lit d'abord [AGENTS.md](AGENTS.md).

Code public, transparence assumée. L'IA propose, l'humain dispose.
