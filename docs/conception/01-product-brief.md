---
livrable: product-brief
projet: Kongruenz, première tranche verticale (kit coopératif de Foyer)
persona: 01-analyste (BMAD, TOGAF phase A)
version: 0.1
date: 2026-12-10
redige_par: agent (rôle conception-bmad, persona 01-analyste)
sources:
  - docs/lettre-de-mission.md (2026-12-10)
  - RFC « Kongruenz, l'exosquelette de communication de la coopérative » (claude.ai/artifact/499YEJrcb3WeEAPAWszRWv, révision 9, lue le 2026-12-10)
  - RFC « Gouvernance et OS pour une CAE, structurée selon l'ADM » (claude.ai/artifact/13NUhEMNSX4e5rVj1odXdf, révision 9, lue le 2026-12-10)
  - dépôt Kongruenz @ 43db7e7 (noyau, ADR-001 à ADR-010)
  - Foyer @ d62fccd (pilote, cockpit v0 pilote/ui/cockpit)
signature_humaine:
  nom: Gilles
  role: PO
  date: 2026-12-10
statut: VALIDÉ par le PO le 2026-12-10 (« Validé, enchaîner »)
---

# Product Brief : Kongruenz, première tranche verticale

*Livrable de l'Analyste · TOGAF phase A (Vision). Les deux RFC sont des brouillons ouverts à l'objection : ce brief les lit, il ne les adopte pas. Les champs que ni la lettre ni les RFC ne tranchent sont marqués `[hypothèse à valider]`. Les affirmations non vérifiées sont marquées « à confirmer ».*

## 1. Vision

Donner à une coopérative de deux associés un **système nerveux vérifiable** : une intention descend par le bus de commandes, un fait remonte par le bus d'événements, chaque fait critique laisse une preuve chaînée et signée, et une vue le montre. La première tranche prouve cette boucle entière **sur la machine d'un associé**, reconstructible depuis Git.

## 2. Stakeholders

| Qui | Rôle dans la tranche |
|---|---|
| Gilles (PO, associé) | décide, relit chaque livrable, tranche les points irréversibles |
| Le second associé | rejoue la reconstruction sur sa machine (critère 7), relit les RFC |
| L'agent (pilote Foyer) | propose et construit, sans consentir, accepter, signer ni fusionner seul |
| Un juriste ou une fédération | valide le glossaire du domaine (phase B) : tant qu'il ne l'a pas fait, données fictives et domaine minimal |
| Foyer et Sluis | références en lecture seule ; toute demande de changement devient une proposition à l'humain |

Personne ne finance la tranche hormis le temps des associés et le coût du modèle (§ 18).

## 3. Drivers business

- **Rendre les doctrines exécutables et testables.** Les deux RFC posent des doctrines (altérité et réversibilité, séparer ce qui lit de ce qui agit, pas de centre caché) qui ne valent rien sans test.
- **Kongruenz devient le kit coopératif de Foyer.** Les kits actuels (Actix, FastAPI, PHP) sont des squelettes de produits ; celui-ci apporte ce que toute coopérative partage.
- **Transmissibilité et reconstruction.** Deux associés, deux machines : tout doit se rejouer depuis Git, y compris la restauration des données.
- **Preuve opposable.** Les décisions de la coopérative doivent laisser une trace que même un administrateur ne peut retoucher sans être vu.

## 4. Problème

Aujourd'hui, une décision entre associés (consentir, objecter, signaler un conflit, ouvrir une RFC) ne laisse aucune trace vérifiable, n'a pas d'émetteur prouvé et ne peut pas être rejouée. Le noyau Kongruenz existant a les briques (bus en mémoire, enveloppe, chaînage SHA-256 hérité de Banko) mais pas assez pour faire foi :

- l'enveloppe (`EventEnvelope`) n'a **ni acteur, ni rôle, ni identifiant de jeton, ni trace, ni commande causante** ;
- la charge utile est un `serde_json::Value` **ouvert** : du texte libre peut y passer ;
- le hachage d'entrée (`compute_entry_hash`) couvre précédent, charge, horodatage et type, **pas l'identifiant d'objet ni la version** ;
- la signature est **optionnelle** (`Option<Vec<u8>>`) ;
- il n'existe ni stockage d'audit complet, ni chemin de commande à droits vérifiés, ni terrain de déploiement.

## 5. Proposition de valeur

- Une **grammaire fermée** (enveloppe complète, charge typée sans texte libre, preuve) qui dit qui a le droit d'émettre quoi.
- Un **audit chaîné et signé obligatoirement**, dont la vérification rejoue la chaîne : une retouche se voit.
- Des **droits portés par des jetons courts** dont seul l'identifiant voyage ; le récepteur revérifie ; le plafond le plus strict gagne.
- Un **terrain cloisonné par défaut** (réseau refusé sauf ouverture nommée, socle Helm qu'un OS ne peut pas affaiblir), reconstructible depuis Git.
- Le tout **sans centre caché** : le cockpit lit, il n'est pas un passage obligé.

## 5bis. Marché et besoin

Sans objet pour la tranche : c'est un outil interne de la coopérative, pas un produit vendu.

- **Premier client réel** : la coopérative des deux associés elle-même.
- **Test de vérité** : deux associés rejouent la tranche sur leurs deux machines (critère 7). Tant que ce n'est pas fait, le besoin reste `[hypothèse à valider]`.
- **Mode de diffusion** : communauté (AGPL-3.0-or-later).

## 6. Personas

| Persona | Objectif | Frustration actuelle |
|---|---|---|
| **Associé** (rôle d'associé, seul OS de la tranche) | émettre un consentement, une objection, un signal de conflit, une proposition de RFC, et savoir que la trace tient | ses décisions vivent dans des fils de discussion, sans preuve ni rejeu |
| **Personne qui tranche une escalade** | décider en connaissance de cause qu'un conflit opérationnel passe en RFC, et que son nom reste attaché à la décision | aucune escalade n'est tracée aujourd'hui |
| **Associé qui reconstruit** | rejouer le terrain sur sa machine depuis Git, restaurer la base, vérifier la chaîne | rien n'est reproductible d'une machine à l'autre |
| **Agent** (lecteur ou acteur) | proposer et construire dans un cadre où il ne peut ni signer ni consentir | — |

## 7. Capacités métier requises

Ordonnées de la plus réversible à la moins réversible :

1. **Lire** l'état et les faits (vue en lecture seule).
2. **Émettre une commande** d'associé dans les quatre vocabulaires (lot 3), à droits vérifiés (lot 4).
3. **Publier un fait** sur le bus d'événements, avec une enveloppe complète (lot 1).
4. **Prouver** chaque fait critique par une entrée d'audit chaînée et signée, et **vérifier** la chaîne par rejeu (lot 2).
5. **Escalader** un signal de conflit vers la chaîne administrative, seulement après une décision humaine nommée (critère 6).
6. **Reconstruire** le terrain depuis Git et **restaurer** la base (critère 7) : point le plus lourd, la restauration touche un état unique.

## 8. Glossaire métier (ubiquitous language DDD)

**Statut : provisoire.** Les termes techniques viennent des RFC. Les termes juridiques (associé, SCOP, CAE, assemblée, conseil) sont **à confirmer** par la recherche de domaine de la phase B (Légifrance, fédérations, réseaux de CAE, ACI, avec source, lien, date de consultation et version du texte) puis par un juriste ou une fédération. D'ici là, le domaine reste minimal et les données sont fictives.

| Terme | Définition de travail | Statut |
|---|---|---|
| **OS** | un module Kongruenz complet (domaine, cas d'usage, adaptateurs) qui porte une entité ou un rôle | RFC, brouillon |
| **Rôle d'associé** | l'OS qui porte ce qu'un associé peut émettre ; le seul OS de la tranche | sens juridique à confirmer |
| **ADCON** (*administrative control*, contrôle administratif ; défini par le PO le 2026-12-12) | fixe les limites : règles, vision, doctrines, carrières, cotation | RFC, brouillon |
| **OPCON** (*operative control*, contrôle opératif ; défini par le PO le 2026-12-12) | conduit les opérations au plus près du terrain | RFC, brouillon |
| **Commande** | une intention, à l'impératif, qui descend par le bus de commandes | noyau existant |
| **Événement (fait)** | ce qui s'est passé, qui remonte par le bus d'événements ; un type appartient à une seule chaîne | RFC, brouillon |
| **Enveloppe** | identifiant, type, date, agrégat et version, acteur, rôle, identifiant de jeton, trace, commande causante | lot 1 |
| **Charge utile** | champs fermés, typés par le type d'événement, jamais de texte libre | lot 1 |
| **Preuve** | hachage chaîné plus signature | lot 2 |
| **Consentement** | un associé déclare ne pas objecter à une proposition | sens de gouvernance à confirmer |
| **Objection** | un refus motivé, recevable seulement sur l'altérité, la réversibilité ou une doctrine | RFC gouvernance, brouillon |
| **Signal de conflit** | un fait opérationnel indiquant un désaccord à arbitrer | RFC, brouillon |
| **Proposition de RFC** | une question posée aux humains avant d'être tranchée | RFC, brouillon |
| **Escalade** | passage d'une chaîne à l'autre, jamais automatique, sur décision humaine nommée | RFC, brouillon |
| **Plafond effectif** | le plus strict entre celui du rôle et les pouvoirs de l'entité | RFC, brouillon |
| **Socle** | le chart de bibliothèque Helm qui porte les garde-fous de tout OS | lot de la lettre |

**Motif des charges sans texte libre.** Une objection a un motif dans une liste fermée (`alterite`, `reversibilite`, `doctrine`) et une référence (identifiant de la doctrine ou de l'objet), pas un commentaire. Le texte libre, s'il existe un jour, vit hors du bus et n'est jamais lu par ce qui agit.

## 9. Bounded contexts pressentis (DDD)

| Contexte | Contenu | Où |
|---|---|---|
| **Noyau** (shared kernel) | enveloppe, bus, port de signature, audit chaîné, vérification des jetons | `crates/kongruenz-kernel` + crates d'adaptateurs |
| **Rôle d'associé** | les quatre types (consentement, objection, signal de conflit, proposition de RFC), leurs commandes et leurs faits, la demande d'escalade | nouveau module `modules/associe` `[hypothèse à valider : nom]` |

Hors tranche : OS d'entité (coopérative, conseil), moteur de règles par juridiction. Les modules existants (koprogo, banko, gestudio, taginy, digital-flows) restent tels quels ; la tranche ne les touche pas.

## 10. Invariants métier critiques

1. Un événement sans signature valide est **refusé** (critère 2).
2. Un jeton expiré, hors portée ou de niveau insuffisant est **refusé** ; le plafond le plus strict gagne (critère 2).
3. Toute retouche de la chaîne d'audit est **détectée** au rejeu (critère 1).
4. Un même message reçu deux fois ou en retard ne produit **qu'un seul effet** (critère 5).
5. Une escalade entre chaînes n'existe **qu'après une décision humaine**, et la trace porte le nom de qui a tranché (critère 6).
6. Un type d'événement appartient à **une seule chaîne** ; une charge utile n'a **que des champs fermés**.
7. Un agent ne consent, n'accepte ni ne signe : le port de signature n'est appelé que pour un acte dont l'acteur est humain `[hypothèse à valider : la signature d'audit est une signature de la plateforme sur l'entrée, distincte du consentement de la personne ; voir § 15]`.
8. Aucun secret ni donnée personnelle en clair dans le dépôt, les journaux, les métriques ou les événements (critère 8).

## 10bis. Flux multi-acteurs

| Capacité | Initiateur | Validateur | Consommateur | Workflow |
|---|---|---|---|---|
| Consentir ou objecter | associé | récepteur (vérifie jeton, portée, niveau) | audit, vue | commande → droits → fait signé → audit → vue |
| Signaler un conflit | associé (ou adaptateur opérationnel) | récepteur | vue | fait OPCON signé ; aucune escalade automatique |
| Escalader en RFC | associé qui tranche | humain nommé, dans le cockpit | chaîne ADCON | conflit affiché → décision humaine → fait « escalade décidée » portant le nom → proposition de RFC |
| Reconstruire | associé | gates (chaîne vérifiée, applications démarrées) | — | Git → k3d → Flux → restauration CNPG → vérification de chaîne |

## 11. Fonctionnalités MVP

Exactement le périmètre de la lettre, rien de plus :

1. **Terrain** : cluster k3d, terrain Kustomize cloisonné (un espace de noms par famille, réseau refusé par défaut, ouvertures nommées), Flux.
2. **Briques** : OpenBao (signature par le moteur transit), Keycloak (jetons courts), PostgreSQL par CloudNativePG, Garage (stockage objet local, buckets séparés).
3. **Noyau** : deux bus en mémoire (lot 1 enveloppe complétée), audit chaîné signé par un port (lot 2 ; clé locale en développement, puis transit OpenBao), quatre vocabulaires à schéma JSON fermé (lot 3), vérification des jetons (lot 4).
4. **Un OS** : le rôle d'associé, déployé par un chart Helm héritant du chart de bibliothèque (socle).
5. **Vue** : le cockpit existant, en lecture seule. **Point ouvert, voir § 15 R1.**

## 12. Fonctionnalités post-MVP

Hors tranche selon la lettre : bus à broker, cockpit Rust, OS d'entité, moteur de règles par juridiction, MLOps, K3s natif, vote entre coopératives. Aussi : chiffrement des preuves vers les clés des associés, effacement par destruction de clé, copie du dernier hachage hors des zones 1 et 2, YubiKeys (hors tranche : clés et données réelles).

## 13. Dimensionnement projet

| Dimension | Valeur estimée |
|---|---|
| Bounded Contexts | 2 (noyau, rôle d'associé) |
| Entités domain estimées | 4 à 6 (Consentement, Objection, SignalDeConflit, PropositionDeRfc, DécisionD'escalade, EntréeD'audit) |
| Endpoints API estimés | 5 à 8 (quatre commandes, une décision d'escalade, lecture des faits, vérification de la chaîne) |
| Catégorie projet | Micro (1-3 BC), mais **lourde en infrastructure** (six briques, Flux, politiques réseau) |

## 14. Contraintes

- **Licence** : AGPL-3.0-or-later.
- **Stack imposée** : Rust (édition 2024) pour le noyau et l'OS ; k3d, Kustomize, Helm, Flux, OpenBao, Keycloak, CloudNativePG, Garage.
- **Sobriété** : aucun module, service ni dépendance qu'un lot n'exige.
- **Secrets** : OpenBao ou SOPS, valeurs fictives en développement ; rien en clair.
- **Données** : fictives ; aucune opération sur des données réelles.
- **RGPD** : aucune donnée personnelle dans les journaux et les métriques ; le droit applicable aux traces d'activité dans l'audit est **à valider avec un juriste**.
- **Machines** : la tranche doit tenir sur la machine de 16 Go (la plus petite fixe la taille). **La machine de sonde de cette session n'a que 7 Go** : la reconstruction complète n'y est peut-être pas jouable (à confirmer).
- **Gouvernance de l'agent** : il ne fusionne rien sur la branche de référence sans acceptation humaine ; il ne pousse rien sans accord.

## 15. Risques

| # | Risque | Probabilité | Impact | Mitigation |
|---|---|---|---|---|
| R1 | **Le cockpit existant ne sait pas afficher un fait d'audit.** Il ne lit que l'en-tête machine du registre, le compte des arbitrages ouverts (`.foyer/evenements.jsonl`) et des signaux signés qui instancient un pilote. Le faire afficher un fait demande un changement dans Foyer, où l'agent n'écrit pas. | certaine | haut (critère « une vue le montre ») | **arbitrage du PO, deux options ci-dessous** |
| R2 | 16 Go trop justes pour six briques + Flux + l'OS ; la machine de sonde n'a que 7 Go | haute | haut (critère 7) | limites strictes par espace de noms ; mesure dès la première levée du terrain ; reconstruction prouvée sur les machines des associés, pas ici |
| R3 | Restauration d'OpenBao et de CNPG mal connue (à confirmer dans leurs documentations) | moyenne | haut | recherche documentée avant le lot, procédure jouée en gate |
| R4 | Garage ne verrouille pas les objets (object lock) : à confirmer | moyenne | moyen | hors tranche pour les preuves externes ; buckets séparés suffisent en dev |
| R5 | Confusion entre la signature d'audit (plateforme) et l'acte humain (consentir) : un agent qui déclenche une signature pourrait sembler « signer » | moyenne | haut (doctrine) | l'enveloppe porte l'acteur ; un fait de consentement n'est accepté que si l'acteur du jeton est humain ; un test le prouve |
| R6 | Contradictions internes à Kongruenz : `CLAUDE.md` dit « Rust uniquement » quand la RFC dit « le langage est un choix d'adaptateur » ; ADR-006 (quatre branches infra) contre la RFC (branches dev et staging) | certaine | faible pour la tranche | amendements proposés par l'architecte, adoptés par l'humain seulement |
| R7 | Domaine juridique faux (SCOP, CAE, associé) | moyenne | haut à terme | phase B sourcée, données fictives, domaine minimal |
| R8 | Charge de maintenance à deux associés (six briques à tenir à jour) | haute | moyen | versions épinglées, Renovate ou équivalent post-tranche |

### R1 : tranché par le PO le 2026-12-10

Réponse du PO, citée telle quelle : « cockpit est un produit foyer ». **Lecture retenue** (à corriger par le PO si elle trahit sa réponse) : le cockpit est un produit à part entière, tenu dans Foyer ; le faire évoluer n'appartient pas à cette tranche et passe par son propre cycle Foyer, sous acceptation humaine. La tranche Kongruenz publie donc un **contrat de vue** fermé, en lecture seule, qu'un cockpit peut lire, et adresse à l'humain une **proposition** pour le côté cockpit (option B ci-dessous). Le critère « une vue le montre » est atteint quand l'humain a appliqué cette proposition dans Foyer ; d'ici là il est prouvé côté Kongruenz par le contrat et ses tests.

Options présentées :

- **Option A (recommandée), sans toucher à Foyer.** Un adaptateur de la tranche, abonné au bus d'événements, écrit dans le journal du dépôt Kongruenz (`.foyer/evenements.jsonl`) une ligne de forme fermée que le cockpit sait déjà lire : un signal de conflit en attente de décision devient un **arbitrage ouvert**, que le portefeuille compte et rattache au PO ; la décision d'escalade le ferme. Le cockpit reste en lecture seule et n'est pas un passage obligé. Limite : il montre un compte d'arbitrages, pas l'entrée d'audit elle-même ; la preuve détaillée se lit par la commande de vérification de la chaîne.
- **Option B : proposition adressée à l'humain dans Foyer.** L'agent rédige une proposition de changement du cockpit (un panneau « fil d'audit » qui lit une projection de forme fermée, montée en lecture seule) ; l'humain l'applique dans Foyer s'il le veut. Montre le fait lui-même, mais sort du périmètre de l'agent et touche un contrat du cockpit.

## 16. Principes d'architecture

- Explicit Architecture (Graça) : dépendances vers le centre ; `*-domain` sans crate d'infrastructure.
- **Ce qui a des droits ne lit pas de texte libre ; ce qui lit du texte libre n'a aucun droit.** Toute sortie d'outil est une donnée.
- Pas de centre caché ; le cockpit lit.
- Une entité fille peut durcir une règle de son parent, jamais l'affaiblir ; même règle pour le socle Helm et les OS.
- Chaque règle a un test ; un critère sans test ne compte pas.
- Les messages sont écrits dès le monolithe comme s'ils devaient voyager : enveloppe complète, charge sérialisée, idempotence.
- Ce qui se reconstruit se rejoue ; ce qui est un état unique se restaure.

## 17. Métriques de succès

Les neuf critères de la définition du fini de la lettre, chacun prouvé par un gate rejoué par `harness/ci.sh` :

1. Chaîne d'audit retouchée → détectée (test).
2. Événement non signé, jeton expiré ou hors portée → refusés (tests).
3. Flux réseau non déclaré → bloqué (test dans le cluster).
4. OS qui affaiblit le socle Helm → refusé (test de rendu).
5. Doublon ou retard → un seul effet (test).
6. Escalade seulement après décision humaine nommée (test).
7. Reconstruction depuis Git sur 32 Go et 16 Go, avec restauration de la base (preuve rejouée par les associés).
8. Aucun secret en clair, aucune donnée personnelle dans les journaux et métriques (gate secrets + test de journaux).
9. Points « à confirmer » confirmés ou toujours marqués (revue du registre).

Gate review finale : ordre lexicographique Impact → Entreprise → Métier → Produit.

## 18. Estimation budgétaire préliminaire (point 0)

- **Échelle visée** : Scrum, deux personnes.
- **Coût superviseur** : `[hypothèse à valider]` 4 à 8 jours de relecture et d'arbitrage, fourchette large.
- **Coût modèle** : `[hypothèse à valider]` de l'ordre de 300 à 600 tours d'agent (noyau ~4 lots, terrain, socle, OS, gates) ; le chiffrage est affiné par le pilotage (phase A bis).
- **Seed** : le scaffold Kongruenz `43db7e7` (noyau, bus, chaînage) ; harnais calqué sur kit-actix.
- **Target de challenge** : `[hypothèse à valider]` à fixer par le PO.

> Estimation = prior incertain, resserré story après story.
