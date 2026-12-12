# Kongruenz, kit coopératif de Foyer : synthèse de la conversation

Date : 10 au 12 décembre 2026. Auteur des idées : le porteur du projet (Gilles Maury). Document destiné à l'agent codeur et à son superviseur.

Ce document est une **synthèse** de la conversation, pas une transcription. Statuts : **[décidé]** par le porteur, **[brouillon]** idée notée sans validation, **[à confirmer]** non vérifié, **[ouvert]** à trancher.

## 1. Documents de référence

- RFC de gouvernance (CAE, structurée selon l'ADM) : https://claude.ai/artifact/13NUhEMNSX4e5rVj1odXdf (compte du porteur, à partager).
- RFC de l'exosquelette : https://claude.ai/artifact/499YEJrcb3WeEAPAWszRWv
- Lettre de mission, première tranche verticale : https://claude.ai/artifact/PTKmVtQUtRdZWgsrPTfTs9 (elle donne la vision et la définition de fini, et demande de lancer le pilote Foyer).
- Dépôts (lecture seule) : github.com/gilmry/kongruenz, github.com/gilmry/foyer, github.com/gilmry/sluis.

## 2. État des dépôts, tel que lu le 10 décembre 2026 (rien exécuté)

**Kongruenz** (dernier commit le 14 mai 2026, environ 3 300 lignes de Rust, AGPL-3.0, Rust seul, MSRV 1.85) :
- Noyau : `crates/kongruenz-kernel` (command_bus, query_bus, event_bus, event_store, ids, money, i18n, page, time…).
- Bus d'événements **en mémoire seulement** (`kongruenz-event-bus-inmemory`). Le bus à broker est annoncé, pas écrit.
- `EventEnvelope` actuelle : event_id, event_type, aggregate_id, aggregate_type, version, occurred_at, payload (JSON). **Il manque** acteur, rôle, identifiant de jeton, trace, causalité.
- `event_store.rs` : contrat de chaînage cryptographique (`entry_hash = SHA-256(prev_hash || payload_hash || timestamp || event_type)`), trait `EventSigner`, `verify_chain`. **Pas d'implémentation de stockage.** ADR-008 en décrit le schéma PostgreSQL.
- Failles de la chaîne telle que conçue : le hachage n'inclut ni l'identifiant du flux ni la version ; la signature est facultative en phase 1 ; sans signature ni copie externe du dernier hachage, un administrateur peut recalculer toute la chaîne ; l'acteur prévu par l'ADR-008 n'est pas dans l'enveloppe.
- Les projecteurs (lecteurs) sont décrits dans l'ADR-008, **sans code**. Instantanés prévus tous les 100 événements.
- Modules : koprogo (domaine commencé : immeuble, AG, résolution, vote), banko (moteur de règles de conformité en YAML par pays), gestudio, taginy, digital-flows (quasi vides).
- ADR-007 : Loki seul pour les journaux.

**Foyer** (dernier commit le 30 novembre 2026) : cadre de pilotage d'agents, trois kits (actix, fastapi, php), gates, pilote (`pilote/BOOTSTRAP.md`, `pilote/parcours.md`), cockpit v0 en Python dans `pilote/ui/cockpit/` (un seul membre, lit des registres de fichiers), ADR-007 du kit-actix sur le cockpit et la coopérative, ROADMAP par capacité C1 à C14 et horizons H0 à H3. La roadmap dit : une case n'avance que sur preuve.

**Sluis** (dernier commit le 29 novembre 2026) : ADR-014 trois zones (production, confiance, hors ligne en ajout seul) ; ADR-017 OpenBao hors cluster ; ADR-022 preuves CyFun archivées en zone 3 ; ADR-023 supervision (Prometheus ou VictoriaMetrics, Loki, Alertmanager, témoin externe) ; ADR-026 CloudNativePG ; ADR-027 stockage des fichiers ; ADR-035 reconstruction de la zone 2 ; ADR-043 cohabitation des zones au démarrage ; ADR-046 alignement k3d et K3s. Grafana n'y est pas décidé. Aucun fichier de déploiement de la supervision n'a été vu : c'est une décision écrite.

## 3. Décisions de la conversation

### Rôle de Kongruenz
- [décidé] Kongruenz est le **kit coopératif de Foyer** et l'**exosquelette de communication** entre les « foyers » (kits, en trois langages), le système nerveux de la coopérative. Vocation d'origine conservée : monolithe de modules, puis extraction d'un module en microservice sans réécriture.
- [décidé] Chaque produit reste libre de son langage : module Rust natif dans Kongruenz, ou kit à part (Python, PHP) branché par le contrat d'événements. Python sera important pour le MLOps. Pas de passage obligé, pas de centre caché.
- [décidé] Le cockpit est un **module comme un autre**, qui écoute et émet avec les mêmes jetons et plafonds, et sera écrit en Rust à terme. Pour la première tranche, l'existant Python reste en lecture seule.
- [décidé] Principe de portage : un domaine pur se porte d'un langage à l'autre ; les tests s'écrivent contre le contrat, pas contre le code. Un ADR de Foyer sur ce principe est à écrire, à mettre sur la roadmap (rattachement probable C3 et C12). [ouvert]

### Architecture et bus
- [décidé] Architecture cible : Explicit Architecture d'Herberto Graça. Les deux bus sont le **bus de commandes (et requêtes)** et le **bus d'événements** : commandes qui descendent, événements qui remontent.
- [décidé] **Quatre vocabulaires** : chaîne administrative (ADCON) ou opérationnelle (OPCON), croisée avec commande ou événement. Un type d'événement appartient à une seule chaîne. L'escalade d'une chaîne à l'autre passe par le cockpit avec une **décision humaine**, tracée dans l'audit.
- [décidé] Messages écrits comme s'ils devaient voyager dès le monolithe : enveloppe complète, charge sérialisée, traitement tolérant aux doublons et aux retards. Bus en mémoire d'abord, interface prête pour un broker.
- [décidé] Les API sont l'entrée et la sortie des bus ; les adaptateurs (CLI, MCP, web, autre OS) sont des adaptateurs primaires sur les mêmes commandes ; une API ne donne jamais le droit d'agir.

### Grammaire et sécurité des événements
- [décidé] JSON avec **schéma fermé**, un fichier de schéma par type d'événement, champ de contexte schema.org activable plus tard (pas de JSON-LD complet au départ). Types au format `module.agrégat.Nom`, avec version du type et type parent.
- [décidé] Enveloppe à compléter : acteur, rôle, identifiant du jeton, trace, causalité ; puis preuve (hachage chaîné, signature).
- [décidé] Jetons de courte durée émis par Keycloak, avec rôle, entité, portée. **Les droits ne voyagent pas dans l'événement, seulement l'identifiant du jeton.** Signature par OpenBao (moteur transit) ; clé locale en développement.
- [décidé] Audit chaîné **seulement pour les décisions, les droits et les points irréversibles** (proposition retenue implicitement ; à confirmer dans la RFC).
- [décidé] Preuves chiffrées vers les clés publiques de **tous les associés** ; la liste des associés est un registre signé dans la chaîne. Chiffrement par personne pour les données personnelles (effacement par destruction de clé). Arrivée et départ d'un associé : règle laissée au domaine et au conseil. [ouvert]
- [décidé] Transparence avant confidentialité. Chaîne vérifiable ; contenu chiffré.

### Stockage et preuves
- [brouillon] Deux niveaux : piste d'audit immuable sur stockage froid bon marché, données vivantes sur stockage rapide. Surveiller délai et coût de sortie de l'archive froide, et copier le dernier hachage hors de portée.
- [brouillon] Ancrage externe (OpenTimestamps) possible ; blockchain publique non retenue ; vote entre coopératives et nature du vote (public, nominatif, secret) à décider plus tard. [ouvert]
- [décidé] Quatre usages de stockage objet, buckets, identifiants et rétentions séparés : archives CloudNativePG ; fichiers des applicatifs (chiffrés par le backend) ; sauvegardes de la zone de confiance ; preuves en zone 3 verrouillées en écriture.
- [brouillon] Garage en développement et pour fichiers et archives ; OVHcloud en piste. **[à confirmer]** : verrouillage d'objets par l'API chez OVH, et qu'il tienne même contre le propriétaire du compte ; capacités de Garage. Pour la zone 3, hébergeur et région distincts de l'hébergeur principal (ADR-014 de Sluis).

### Infrastructure
- [décidé] Infrastructure as code à chaque échelle : OpenTofu ou Terraform (machines), Ansible (machines), Kustomize (terrain du cluster), Helm (applicatif), Flux depuis Git. Le porteur affirme que Sluis a déjà tranché Kustomize pour l'infra et Helm pour l'applicatif : **[à confirmer]**, non retrouvé dans les ADR lus.
- [décidé] Un OS est une release Helm, issue d'un **chart de base versionné** (chart de bibliothèque) que tous héritent ; la personnalisation reste à l'intérieur ; un test échoue si un OS affaiblit un garde-fou.
- [décidé] Au départ, zones dans le même cluster, séparées par espaces de noms (confiance : OpenBao et Keycloak ; données : PostgreSQL ; OS ; applicatifs), refus réseau par défaut, ouvertures nommées, tests de flux interdits. Limite assumée : un espace de noms isole des charges, pas des administrateurs ; éclatement des zones dès le premier revenu (ADR-043 de Sluis).
- [décidé] Le développement est la **graine fractale** : version complète en petit, mêmes règles. Branche `dev` avec règles assouplies (liste courte, écrite, bloquante à la promotion) et branche `staging` identique à la production, déployable partout.
- [décidé] Échelle : k3d sur poste, k3d sur VPS, K3s natif un nœud, superviseur plus workers, plusieurs superviseurs en haute disponibilité, zones éclatées, un cluster par coopérative. Le passage k3d vers K3s est une **reconstruction depuis Git** avec restauration des états (OpenBao : instantané après chaque rotation, arrêt des écritures, restauration, déverrouillage, vérification d'un échantillon de clés ; procédure exacte **[à confirmer]**). PostgreSQL par CloudNativePG, restauré depuis l'archive ; la base de clés se restaure avec.
- [décidé] Machines : i7 12 cœurs, 32 Go, Ubuntu natif (rejoue la production) ; i5 8 cœurs, 16 Go (fixe la taille du paquet minimal). Un cluster par associé, identiques et reconstructibles depuis Git, interchangeables.
- [décidé] Zone 3 matérialisée par les **YubiKeys** : chaque associé peut reconstituer la zone de confiance sur son portable. **Un seul associé suffit** pour déverrouiller OpenBao (clé de récupération chiffrée avec age vers les deux associés). Risque accepté : une seule clé compromise ouvre tout ; compensations : audit hors machine, alerte à chaque déverrouillage, clé de secours par associé rangée ailleurs. Greffon YubiKey pour age et passage de YubiKey **[à confirmer]**. Sauvegardes de Sluis aujourd'hui chiffrées vers la seule clé du superviseur : à adapter à deux associés.
- [décidé] Observabilité : Prometheus, Alertmanager, Grafana (métriques) et Loki (journaux) pour exploiter ; audit chaîné pour la preuve. OpenTelemetry **[à confirmer]**, en flux technique séparé des événements métier.

### Domaine juridique et OS
- [décidé] Établissement en **France**. Forme : SARL au régime SCOP, qui fait CAE. (La RFC de gouvernance parle encore de « SCOP ou SCIC » : à harmoniser.) Rien de ceci n'est un avis juridique ; validation par un juriste ou une fédération de SCOP.
- [décidé] Démarche legal tech : jumeau numérique du droit réel, contextes délimités par juridiction, chaque règle cite texte, date et version ; **les agents cherchent d'abord les sources officielles** (Légifrance, fédérations, réseaux de CAE) et produisent un glossaire validé par un juriste avant tout codage de règle juridique.
- [brouillon] Moteur de règles versionné, arbre de paquets : monde, continent, région, pays, type, sous-type ; héritage qui durcit sans affaiblir ; composition de plusieurs types (SCOP et CAE). Pistes à vérifier : principes de l'ACI, recommandation OIT, société coopérative européenne, acte uniforme OHADA, Japon, coopératives agricoles françaises.
- [brouillon] Veille réglementaire : un agent lecteur propose une issue, un humain tranche, la règle est révisée dans une nouvelle version avec tests, l'ancienne est conservée.
- [décidé] Modules : coopérative (constitution au centre, conseil autour, exécution en périphérie), conseil (entité fille), rôle d'associé ; un OS par entité et par rôle, chacun avec domaine, cas d'usage, adaptateurs ; création seulement quand un cas d'usage réel le demande, suivant la roadmap par capacité. La règle du silence appartient au conseil, pour les grains horizontaux réversibles ; la constitution ne change que par consentement explicite. Chaque associé a son OS personnel, issu d'un kit de base, personnalisable (contenu de la personnalisation : [ouvert]).

### MLOps et télémétrie
- [brouillon] Les deux bus et les lectures servent de télémétrie. Modèles = lecteurs sans droits, qui proposent ; leurs sorties passent par le bus comme événements typés ; traçabilité du modèle et des données d'entraînement. Non supervisé d'abord (anomalies, regroupement, recherche sémantique), supervisé plus tard. En gouvernance : jamais de classement de personnes. Lieu d'entraînement : [ouvert]. Python pour cette brique.

## 4. Première tranche verticale (cap de la lettre de mission)

Cluster k3d sur le i7, terrain Kustomize, espaces de noms cloisonnés, OpenBao et Keycloak, PostgreSQL via CloudNativePG, stockage objet local, noyau Kongruenz (deux bus en mémoire, enveloppe complétée, audit chaîné), un OS « associé » déployé par chart Helm hérité, cockpit en lecture seule. Critère central : un événement signé traverse la chaîne, laisse une entrée d'audit, et le cockpit l'affiche.

**Exécution : par le pilote Foyer** (`/foyer`, `pilote/BOOTSTRAP.md`), pas planifiée par la lettre. Le superviseur lance la pipeline Foyer, tient le registre d'état, passe les gates avant toute fusion, s'arrête aux points irréversibles. La définition de fini (phase A de la lettre) exprime ce que le projet doit prouver et s'ajoute aux gates.

## 5. Points ouverts et à vérifier

- Confirmer dans Sluis : Kustomize pour l'infra et Helm pour l'applicatif ; Grafana ; déploiement réel de la supervision.
- Vérifier : verrouillage d'objets chez OVH, capacités de Garage, greffon YubiKey pour age, restauration d'OpenBao, OpenTelemetry, schema.org en JSON-LD, références de cybernétique (Ashby, Stafford Beer), toute référence juridique.
- Décider : qui rechiffre l'archive à l'arrivée d'un associé ; lecteurs des preuves (auditeur externe ?) ; personnalisation des OS ; lieu d'entraînement des modèles ; nature du vote entre coopératives ; ADR de portage ; harmonisation SCOP, SCIC et CAE entre les deux RFC.
- Corriger dans les RFC : la roadmap de Foyer va jusqu'à C14, la RFC de gouvernance cite C1 à C12.
- Accès à donner aux agents : recherche web et partage de la RFC de gouvernance.
- Hypothèse de lecture : « Suisse » et « Slush » entendus à la voix désignent Sluis ; « congruence » désigne Kongruenz.
