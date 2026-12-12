# RFC — Kongruenz, l'exosquelette de communication de la coopérative

Dec 10, 2026 · @Gilles

Statut : brouillon, ouvert à l'objection. Cette RFC propose de faire de Kongruenz le kit coopératif de Foyer : le système nerveux qui relie les OS de la coopérative par deux bus, commandes et événements, dans une grammaire fermée, avec des droits portés par des jetons signés et une piste d'audit chaînée. Elle complète la RFC de gouvernance et d'OS pour une CAE, et demande à l'associé de relire le modèle et de trancher les points listés à la fin.

## Phase préliminaire : principes et doctrines

L'exosquelette hérite des doctrines de la RFC de gouvernance. Il n'en crée pas de nouvelles : il les rend exécutables et testables.

- Altérité et réversibilité d'abord, avant tout coût. Un point irréversible ne passe jamais par silence.
- Ce qui a des droits ne lit pas de texte libre, et ce qui lit du texte libre n'a aucun droit. Un modèle ou un agent lecteur propose, il n'agit pas.
- Un agent rédige, lit et propose ; il ne consent, n'accepte ni ne signe jamais seul.
- Pas de centre caché : aucun module, cockpit compris, n'est un passage obligé. On peut le débrancher sans casser les échanges entre les autres.
- Le langage est un choix d'adaptateur. Le contrat (grammaire, bus, jetons) est commun ; chaque module choisit son langage.
- Une entité fille peut durcir une règle de son parent, jamais l'affaiblir. Le plafond effectif est le plus strict de la chaîne.
- Chaque règle a un test. Un critère sans test ne compte pas.
- Sobriété : on n'ajoute un module, un service ou un broker que lorsqu'une capacité de la roadmap l'exige.

## Phase A, vision : le système nerveux de la coopérative

Kongruenz devient le kit coopératif de Foyer. Là où les kits actuels (Actix, FastAPI, PHP) sont des squelettes de produits, celui-ci apporte ce que toute coopérative partage : deux bus, des jetons signés, une piste d'audit chaînée et des modèles d'OS pour les entités et les rôles.

Il fonctionne d'abord en monolithe modulaire, bus en mémoire, puis un module s'extrait en service quand une capacité de la roadmap l'exige. Seul le transport des bus change : le domaine ne sait pas s'il est en mémoire ou distribué.

### Horizons

Les horizons restent des déclencheurs, jamais des dates, alignés sur H0 à H3 de la roadmap de Foyer et sur les paliers de Sluis.

- Aujourd'hui : deux associés, chacun sur sa machine, un cluster k3d identique et reconstructible depuis Git.
- Premier revenu ou premiers comptes réels : un VPS en K3s natif.
- Croissance : superviseur et workers, puis zones éclatées.
- Fédération : un cluster par coopérative, avec le plafond du parent imposé à l'enfant.

### Périmètre de la première tranche

Une tranche verticale complète, sur une machine d'associé :

1. un cluster k3d avec le terrain Kustomize cloisonné ;
2. OpenBao, Keycloak, PostgreSQL via CloudNativePG, un stockage objet local ;
3. le noyau Kongruenz avec les deux bus en mémoire et l'audit chaîné ;
4. un OS, le rôle d'associé, déployé par un chart Helm ;
5. le cockpit existant, branché en lecture seule.

Critère de réussite : un événement signé traverse la chaîne, laisse une entrée dans l'audit, et le cockpit l'affiche.

## Phase B, métier : deux chaînes, qui émet quoi

L'exosquelette reprend les deux chaînes de la RFC de gouvernance. L'ADCON fixe les limites, l'OPCON décide à l'intérieur. Chaque chaîne a son propre vocabulaire, et un type d'événement appartient à une seule chaîne : cela dit qui a le droit de l'émettre.

|  | Chaîne administrative (ADCON) | Chaîne opérationnelle (OPCON) |
| --- | --- | --- |
| Rôle | règles, vision, doctrines, carrières, cotation | conduite des opérations au plus près du terrain |
| Exemples de commandes | adopter une doctrine, attribuer un rôle, ouvrir une RFC | demander un déploiement, trancher un arbitrage |
| Exemples d'événements | doctrine adoptée, rôle attribué, RFC ouverte, règle révisée | signal reçu, déploiement fait, incident ouvert |

### Escalade

Le passage d'une chaîne à l'autre, par exemple un conflit opérationnel qui part en RFC, n'est jamais automatique. Il passe par le cockpit et par une décision humaine. Le cockpit relaie et affiche, la personne décide, et la décision laisse sa trace dans l'audit avec le nom de qui a tranché.

### Entités et rôles

Chaque entité et chaque rôle est un OS, c'est-à-dire un module Kongruenz complet avec son domaine, ses cas d'usage et ses adaptateurs. La coopérative, le conseil et le rôle d'associé sont séparés dès le départ, car le droit distingue l'assemblée, la gérance ou le conseil, et l'associé. L'entité de départ est une SARL au régime SCOP qui fait CAE, établie en France. La règle du silence appartient au conseil, pour les points réversibles d'un seul cercle ou produit ; la constitution ne change que par consentement explicite.

## Phase C, systèmes d'information : grammaire, bus, audit, jetons

### Deux bus, quatre cases

L'architecture d'Herberto Graça donne deux bus : le bus de commandes, qui porte les intentions et descend, et le bus d'événements, qui porte les faits et remonte. Croisés avec les deux chaînes, ils donnent quatre vocabulaires : commandes et événements administratifs, commandes et événements opérationnels. En monolithe les bus sont en mémoire ; en multiservice ils passent par un broker, et seul le transport change.

### Grammaire des événements

Un événement a trois parties.

- **L'enveloppe**, toujours la même : identifiant, type, date, agrégat et version, plus l'acteur, son rôle, l'identifiant du jeton, la trace et le lien avec la commande qui l'a causé. Les quatre derniers champs manquent dans l'enveloppe actuelle de Kongruenz.
- **La charge utile**, typée par le type d'événement, aux champs fermés et sans jamais de texte libre.
- **La preuve** : le hachage chaîné et la signature.

Le type garde le format de Kongruenz (module, agrégat, nom), avec une version du type et un type parent, à la manière de schema.org : un lecteur qui ne connaît pas le type précis comprend au moins son parent. Le format de départ est du JSON avec un schéma fermé par type et un champ de contexte schema.org activable plus tard.

### Audit chaîné

Les événements critiques (décisions, droits, points irréversibles) sont chaînés : chaque entrée hache la précédente, ce qui rend toute retouche détectable. La chaîne de Banko est la base, avec trois corrections : l'acteur entre dans l'enveloppe, le hachage couvre l'identifiant de l'objet et la version, et la signature devient obligatoire, faite par OpenBao via son moteur de transit sans jamais montrer la clé. Le dernier hachage est copié hors de portée des zones 1 et 2.

Les preuves sont chiffrées vers les clés publiques de tous les associés, qui les lisent chacun avec leur clé. La liste des associés est un registre signé, dans la chaîne. Les données personnelles sont chiffrées par personne : détruire la clé les efface sans casser la chaîne.

### Jetons et droits

Les jetons sont de courte durée, émis par Keycloak, avec rôle, entité et portée. Seul l'identifiant du jeton voyage dans l'événement, pas les droits, qui seraient périmés en route. Le récepteur vérifie la signature, la portée et son propre niveau d'accès avant d'agir. Le plafond effectif est le plus strict entre celui du rôle et les pouvoirs de l'entité.

### API et adaptateurs

Les API sont l'entrée et la sortie des bus : chaque OS expose son domaine par un contrat. Les adaptateurs branchent les exécutants interchangeables : un humain, un agent, une interface en ligne de commande, un serveur MCP, le cockpit. Les messages sont écrits dès le monolithe comme s'ils devaient voyager : enveloppe complète, charge sérialisée, traitement tolérant aux doublons et aux retards.

### Télémétrie et MLOps

Les deux bus produisent une télémétrie typée et sans donnée personnelle. À côté, OpenTelemetry porte la télémétrie technique, et l'identifiant de trace voyage dans l'enveloppe. Les modèles sont des lecteurs sans aucun droit : ils écoutent le bus et publient des suggestions sous forme d'événements typés. On commence par le non supervisé (anomalies, regroupement d'arbitrages proches, recherche sémantique), le supervisé viendra avec l'historique. En gouvernance, un modèle signale, il ne classe jamais des personnes, et un humain tranche.

## Phase D, technologie : kit, déploiement, stockage

### Kongruenz comme kit coopératif

Kongruenz est un monorepo Rust : un noyau partagé (bus, enveloppes, audit chaîné), des modules métier et un binaire monolithe qui les assemble. Il n'est pas un passage obligé. Un produit est soit un module natif Rust, soit un kit à part (FastAPI, PHP, Actix) branché sur les bus par le contrat d'événements. Python reste le choix naturel pour le MLOps. Le cockpit sera écrit en Rust et utilisera directement le noyau ; en attendant, l'existant en Python reste en lecture seule. Un ADR de Foyer sur le principe de portage entre langages est à écrire, car il n'est pas assez clair.

### Déploiement

| Brique | Rôle |
| --- | --- |
| OpenTofu | machines et réseau |
| Ansible | configuration des machines |
| Kustomize | terrain du cluster : espaces de noms, réseau, politiques, Flux, supervision |
| Helm | applicatif : chaque OS est une release |
| Flux | réconciliation depuis Git, déploie Helm et Kustomize |

Le partage Kustomize pour l'infrastructure et Helm pour l'applicatif est indiqué comme déjà tracé dans Sluis ; il est à confirmer dans ses ADR.

Tous les OS héritent d'un chart de bibliothèque Helm versionné, qui porte les garde-fous : ressources, réseau sortant borné, droits cadrés, secrets venant d'OpenBao. La personnalisation reste à l'intérieur de l'OS. Un test échoue si un OS affaiblit le socle, et les nouvelles versions du socle sont proposées, reprises à la décision de chaque OS, les correctifs de sécurité étant signalés comme tels.

### Cloisonnement

Au début, tout vit dans un même cluster. Kustomize garantit le cloisonnement par l'architecture : un espace de noms par famille (confiance, données, OS, applicatifs), des politiques réseau qui refusent tout par défaut, des ouvertures nommées une à une, et des tests qui tentent un flux interdit. Un espace de noms isole des charges, pas des administrateurs : c'est une étape avant l'éclatement des zones de Sluis.

### Identité, secrets et données

- Keycloak pour l'identité, OpenBao pour les secrets et la signature.
- Chaque associé matérialise la zone 3 avec sa YubiKey. Un seul associé suffit à déverrouiller OpenBao, par une clé de récupération chiffrée avec age vers les deux associés. La compromission d'un seul associé peut donc tout ouvrir : le risque est accepté et limité par une journalisation hors machine, une alerte à chaque déverrouillage et une clé de secours rangée à part.
- PostgreSQL toujours par CloudNativePG, restauré depuis l'archive à chaque reconstruction, avec la base de clés d'effacement.

### Stockage objet

Au moins quatre usages séparés, chacun avec ses identifiants et sa rétention : les archives de la base, les fichiers des applicatifs, les sauvegardes de la zone de confiance, et les preuves de la zone 3 en ajout seul et verrouillées. En développement, un serveur S3 local (Garage) avec des buckets séparés. Pour les preuves, un service externe, OVH étant la piste : le verrouillage d'objets par l'API est à vérifier, notamment qu'il tienne contre le propriétaire du compte. L'archive des preuves anciennes peut aller sur le stockage le moins cher, la chaîne de hachages la rendant vérifiable.

### Supervision

Prometheus ou VictoriaMetrics, Alertmanager et Grafana pour les métriques, Loki pour les journaux, comme Sluis le décide dans son ADR de supervision. Ces données servent à exploiter et peuvent être perdues. Ce qui fait foi, c'est l'audit chaîné.

## Phases E et F, plan : passage à l'échelle et ordre de construction

La roadmap par capacité de Foyer reste la colonne vertébrale : une case n'avance que sur preuve, et chaque étape s'ouvre sur un événement, pas sur une date. Le développement est la graine du motif fractal : les autres échelles ajoutent des surcouches Kustomize, avec les mêmes briques à chaque niveau. Une branche dev assouplit les règles pour avancer, une branche staging, déployable n'importe où, porte les mêmes règles et le même paquet que la production, seuls les paramètres changeant.

### Étapes de passage à l'échelle

| Étape | Environnement | Ce qui change |
| --- | --- | --- |
| 1 | poste de développement, k3d, un cluster par associé | graine : tout le terrain, données fictives |
| 2 | k3d sur un VPS | même paquet, hors du poste |
| 3 | K3s natif sur le VPS, un seul nœud | plus sobre, visé pour la production |
| 4 | un superviseur et des workers | le superviseur ne porte plus les charges |
| 5 | plusieurs superviseurs en haute disponibilité | nombre impair, base de contrôle intégrée ou externe |
| 6 | zones éclatées | la zone de confiance sur sa propre machine |
| 7 | un cluster par coopérative, fédérés | plafond du parent imposé à l'enfant |

Trois façons de grandir existent : la charge, le nombre de modules, le nombre de coopératives. À deux associés, la limite probable est d'abord la maintenance humaine, pas la capacité des machines.

### Passer d'une étape à l'autre

Le passage n'est pas une migration à chaud mais une reconstruction depuis Git. Les charts Helm et les surcouches Kustomize sont les mêmes ; seule la couche cluster change, par Ansible ou OpenTofu. Ce qui se reconstruit se rejoue, ce qui est un état unique se restaure : OpenBao depuis un instantané (pris après chaque rotation de clé, l'ancien ne devant plus écrire ensuite), PostgreSQL depuis l'archive de CloudNativePG avec la base de clés. Une restauration est prouvée quand un échantillon de clés se désenveloppe et que les applications démarrent. La procédure exacte d'OpenBao est à confirmer dans sa documentation.

Chaque associé peut rejouer la production sur sa machine, un portable Ubuntu natif de 32 Go et une machine de 16 Go. La plus petite fixe la taille du paquet de développement, avec des limites strictes par espace de noms. Les données réelles restaurées sur un portable sont chiffrées et ouvertes par la YubiKey ; pour les exercices courants, des données fictives suffisent.

### Ordre de construction proposé

1. Le noyau : enveloppe complétée (acteur, rôle, jeton, trace), audit chaîné signé, bus en mémoire.
2. Le terrain k3d : Kustomize cloisonné, OpenBao, Keycloak, CloudNativePG, stockage local.
3. Le chart de bibliothèque Helm et un premier OS, le rôle d'associé.
4. Le cockpit existant branché en lecture seule, puis le cockpit Rust sur le bus.
5. Le bus à broker, quand un premier module est extrait.
6. Les OS d'entité (coopérative, conseil), après le cadrage réglementaire.
7. Le MLOps, quand l'historique d'événements le justifie.

## Phases G et H : implémentation, gate review, limites

### Implémentation

On construit avec les gates de Foyer. Chaque règle a un test, et un critère sans test ne compte pas dans le verdict. Les tests visent le contrat et non le code, ce qui prouve aussi la fidélité d'un portage d'un langage à l'autre. Sont testés en particulier : un flux réseau interdit échoue, un OS qui affaiblit le socle Helm est refusé, un événement dont la chaîne est rompue est détecté, un message dupliqué ou en retard ne casse rien.

### Veille réglementaire

Le domaine est un jumeau numérique du droit, et le droit change. Un agent lecteur surveille les textes et ouvre une issue rattachée à la règle touchée, sans rien modifier. Un humain, avec un juriste, tranche ; la règle est révisée dans une nouvelle version avec ses tests, et l'ancienne est conservée pour savoir ce qui s'appliquait à une décision passée. Chaque règle cite sa source, sa date et sa version. Le moteur de règles est versionné, avec un paquet par juridiction et par type de coopérative, héritant d'un socle universel : monde, continent, pays, type, sous-type, un niveau pouvant durcir son parent sans l'affaiblir et un type pouvant en composer plusieurs.

### Gate review

La gate review de la RFC de gouvernance s'applique, avec ses quatre étages et son verdict lexicographique. Elle vérifie en plus que les chaînes d'audit sont intactes, que les politiques réseau tiennent, que les jetons ne sont pas sur-exposés, et que les ADR dont la date de réexamen est passée sont rouverts.

### Limites assumées

- À deux associés, un seul suffisant pour déverrouiller OpenBao : la compromission d'un seul ouvre tout.
- Une seule machine ou un seul cluster n'offre aucune redondance.
- Le modèle est lourd pour la sobriété que Foyer défend : chaque OS est un produit à maintenir, d'où deux ou trois OS au début.
- Le bus à broker n'existe pas encore dans Kongruenz ; seul le bus en mémoire est écrit.
- La chaîne d'audit de Banko est une interface et une fonction de hachage, pas encore un stockage complet.
- Rien de ceci n'est un avis juridique.

## Points à décider et à valider

L'associé est invité à répondre à chacun, ou à rompre le silence sur ceux qui touchent l'altérité, la réversibilité ou une doctrine.

### À décider entre associés

| Point | Question |
| --- | --- |
| Format | JSON à schéma fermé au départ, JSON-LD complet plus tard ou jamais ? |
| Ancienne archive | qui rechiffre les preuves vers un nouvel associé, et selon quelle règle ? À laisser au domaine et au conseil. |
| Vote entre coopératives | public, nominatif ou secret ? Une blockchain n'est utile qu'à ce cas, plus tard. |
| Entraînement des modèles | sur un poste ou sur un serveur de la coopérative ? |
| Personnalisation des OS | que voudrait personnaliser chaque associé en premier ? |
| Unanimité d'OpenBao | un seul associé suffit aujourd'hui ; faut-il revoir ce choix avec la croissance ? |
| Cockpit | remplacement par la version Rust : à quel moment ? |

### À valider avec un juriste

- Le cadrage de la SARL au régime SCOP faisant CAE, établie en France, et le droit propre aux CAE.
- Les conditions du vote électronique en assemblée générale.
- Le droit applicable aux traces d'activité des personnes dans la piste d'audit, et à leur effacement.

### À confirmer par recherche

Rien de ce qui suit n'est vérifié, la recherche web n'ayant pas été disponible pendant la rédaction.

- Le partage Kustomize pour l'infrastructure et Helm pour l'applicatif, indiqué comme déjà tracé dans Sluis.
- Le verrouillage d'objets chez OVH par l'API, et sa résistance au propriétaire du compte ; les capacités de Garage sur ce point.
- Le greffon YubiKey pour age, et le passage des YubiKeys sous WSL.
- La procédure de restauration d'OpenBao et de CloudNativePG.
- L'état actuel d'OpenTelemetry et de schema.org.
- Les références de cybernétique : la loi de la variété requise d'Ashby, le modèle du système viable de Stafford Beer, la rétroaction.
- Les modèles coopératifs et directives mondiaux : principes de l'Alliance coopérative internationale, recommandation de l'OIT, société coopérative européenne, acte uniforme de l'OHADA, et les équivalents américains et asiatiques, dont le Japon.

### Règle de décision de cette RFC

Une rupture du silence n'est recevable que sur l'altérité, la réversibilité ou une doctrine. Sans issue, l'organe désigné par l'entité tranche. Rien n'est adopté tant que les points à valider avec un juriste n'ont pas reçu de réponse.
