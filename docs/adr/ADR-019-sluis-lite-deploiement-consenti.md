# ADR-019 — Sluis Lite : le déploiement d'une application est un acte consenti dans Kongruenz

## Statut

**Accepté** par le PO (Gilles) le 2026-12-12 : « Signe les 2 ADR, vas-y, tu peux y aller ». La
signature est celle du PO, consignée par l'agent. Version acceptée : avec la précision du PO (trois
rôles, substrat en paramètre) et le passage en ADM.

**Proposé** le 2026-12-12 par l'agent superviseur de la tranche.

> Demande du PO, 2026-12-12 : « tu crées dans le dépôt Kongruenz un ADR et dans le dépôt Sluis un ADR
> pour Sluis Lite et on fait converger les deux projets ».

Pendant de **Sluis ADR-047** (« Sluis Lite, un MCP local qui demande, Kongruenz qui consent, Flux qui
applique »), proposé le même jour sur la branche locale `adr/047-sluis-lite` de Sluis. Le PO lève,
pour ce seul ADR, la règle de la lettre selon laquelle les agents n'écrivent pas dans Sluis. Les deux
ADR se révisent ensemble.

**Hors de la tranche.** La lettre de mission ne contient ni module de déploiement ni Sluis Lite.
Cet ADR fixe la forme ; le travail vient après la story 4.5, sur décision du PO (règle de sobriété).

## Contexte

- Le PO veut déployer les applications de la coopérative depuis le poste, par un serveur MCP **local**
  (Sluis en stdio), sans serveur exposé sur Internet.
- Sluis complet attend une approbation dans un environnement GitHub protégé (Sluis ADR-012 et ADR-013).
  Cette approbation n'existe pas encore (condition H2 de Sluis).
- La tranche construit exactement ce qu'il faut pour approuver soi-même :
  - un acte consenti par un humain nommé, avec son jeton (ADR-012) ;
  - un fait signé et chaîné dans l'audit, vérifiable par rejeu (ADR-011) ;
  - le refus des actes portés par un jeton d'agent ;
  - un terrain k3d où Flux applique depuis Git (ADR-014, ADR-018).
- Règles de la lettre qui s'appliquent : « Un agent propose et construit. Il ne consent, n'accepte ni
  ne signe jamais seul » ; « Ce qui lit du texte libre n'a aucun droit d'action, et ce qui agit ne lit
  pas de texte libre » ; « Pas de centre caché ».

## Décision proposée

1. **Déployer est un acte, dans la chaîne OPCON.**
   - Une commande `deploiement.demande.Demander` (version 1) porte :
     - l'application, prise dans une liste fermée ;
     - la révision Git, un commit complet ;
     - l'environnement : `dev`, `staging` ou `production` (ADR-015, décision A10).
   - Aucun champ en texte libre.
   - Les faits qui en découlent : `deploiement.demande.Demandee`, `deploiement.demande.Autorisee`,
     `deploiement.demande.Appliquee`, `deploiement.demande.Echouee`. Chacun déclare son type parent
     (décision « type parent » du registre).
2. **Une demande portée par un jeton d'agent est une proposition.**
   - Sluis Lite dépose la commande avec le jeton de l'agent qui la demande. Le noyau refuse les actes à
     ce jeton : elle reste `Demandee`.
   - Elle ne devient `Autorisee` que par la commande d'un humain nommé, avec **son** jeton et la portée
     `deploiement` de l'environnement visé.
   - Le nom de cet humain entre dans l'audit, comme pour l'escalade (DoD 6).
3. **L'exécutant ne lit que des faits typés.**
   - L'exécutant appartient à Sluis (Sluis ADR-047 § 4). C'est un abonné sans modèle de langage.
   - Il vérifie la signature et le chaînage de `Autorisee` avant d'agir, comme la projection de la
     story 3.1.
   - Il fait réconcilier par Flux la seule révision nommée. Il rend `Appliquee` ou `Echouee` par une
     commande à son propre jeton machine, de portée limitée à ces deux faits.
4. **Kongruenz porte le contrat de ces types, Sluis porte la règle de ce qui est déployable.**
   - Les types entrent dans `docs/contrat/openapi.yaml` (ADR-013) par une version nouvelle du contrat.
   - Sluis les lit et ne les recopie pas.
   - Le contrat du dépôt cible (Sluis ADR-034) reste dans Sluis.
5. **Pas de centre caché.**
   - Sluis Lite est un adaptateur primaire parmi d'autres : la ligne de commande et le cockpit peuvent
     déposer la même commande.
   - Sans Sluis Lite, on déploie toujours depuis Git par Flux.
   - Le cockpit affiche les demandes en attente de consentement et ne décide rien (décision A9).
6. **Convergence avec Sluis.**
   - Mêmes versions, épinglées par empreinte, lues dans un seul fichier de chaque côté. Toute
     différence est un écart écrit au registre (Sluis ADR-046 § 6).
   - Sluis reprend par copie les manifestes du terrain de Kongruenz après la story 4.6 : proposition
     du 2026-12-12, `docs/propositions/sluis-depuis-terrain.md`.

## Alternatives écartées

- **Un Sluis public sur Internet comme point d'entrée** : surface exposée sans besoin sur le poste.
- **Approuver dans GitHub** : dépend de H2 et d'un tiers ; la preuve ne se vérifie pas dans Kongruenz.
- **Un module de déploiement qui exécute lui-même** : Kongruenz deviendrait passage obligé, et celui
  qui exécute ne détiendrait plus la règle de ce qui est déployable.
- **Laisser l'agent appeler Flux ou kubectl** : l'agent lit du texte libre, il ne reçoit aucun droit
  d'action.

## Conséquences

- Un module `deploiement`, sur le modèle de l'OS d'associé :
  - un domaine pur et ses cas d'usage ;
  - la règle V5 du gate `verify` élargie à ses crates, ce qui demande la décision du PO ;
  - une version nouvelle du contrat ;
  - des mutants déclarés sur le refus du jeton d'agent et sur la vérification avant application.
- Des jetons machine avec portée, dans Keycloak : agent demandeur, exécutant.
- Des stories proposées après la 4.5 :
  - L.1 : types et contrat ;
  - L.2 : domaine et cas d'usage ;
  - L.3 : adaptateur et règle V5 ;
  - L.4 : exécutant abonné, côté Sluis ;
  - L.5 : bout en bout sur k3d, jusqu'à une application déployée après un consentement nommé.
- Deux ADR à garder d'accord, celui-ci et Sluis ADR-047.

## Points ouverts

- Le transport de Sluis Lite vers Kongruenz : `POST /v1/commandes` en local ou un bus à broker
  (ADR-004, non choisi).
- Le registre d'habilitations est en mémoire du processus (ADR-012) : à revoir si l'exécutant tourne
  dans un autre processus.
- Les applications de la liste fermée et leur dépôt cible : à fixer avec le PO.

## Précision du PO, 2026-12-12 (avant signature)

> « À partir du moment où on a séparé la commande, l'exécution et l'événement, […] on a un Sluis en
> stdio, un Kongruenz qui valide l'humain et l'exécutant qui déploie sur OVH aussi, ça change rien. Ce
> qui compte, c'est que ce soit passé par une chaîne d'audit. »

1. **Trois rôles, un seul circuit.**
   - **Sluis lecteur** : MCP en stdio, conduit par un agent. Il diagnostique et dépose
     `deploiement.demande.Demander` avec son jeton d'agent.
   - **L'humain** : il consent dans Kongruenz avec son jeton. Par défaut, c'est l'OS d'associé avec
     une portée `deploiement` par environnement ; un OS opérateur distinct ne se justifie que si
     l'opérateur n'est pas un associé (option retenue par défaut, réversible).
   - **Sluis exécutant** : il applique sur son substrat.

   Aucun jeton ne passe d'un OS à l'autre : chacun présente le sien (ADR-012).
2. **Le substrat est un champ de la demande et du consentement**, au même titre que la révision et
   l'environnement : `poste-k3d`, `vps-k3s`, OVH, selon les substrats d'ADR-018.
   - Un exécutant refuse un fait autorisé pour un autre substrat que le sien.
   - Le circuit est identique de la marche 1 à la marche 7. Seuls l'exécutant et ses règles changent
     (chez OVH : Sluis ADR-034 et ADR-010).
3. **La preuve, c'est la chaîne d'audit.** Un déploiement sans fait `Autorisee` vérifiable est un
   écart, quel que soit le substrat. La vérification ne dépend pas de l'exécutant :
   - rejeu de la chaîne avec les clés publiques archivées (story 1.9) ;
   - comparaison au dernier hachage copié dans le bucket `preuves` (zone 3).
4. **Écart avec Sluis constaté le 2026-12-12.** `sluis_verifier_depot`, en stdio, juge Kongruenz non
   conforme au contrat v1 du dépôt cible, qui demande `infrastructure/`, un workflow GitHub et une
   charge déclarée. Sluis ADR-047 propose une version 2 du contrat, qui reconnaît `deploiement/` et
   l'approbation par fait d'audit.

## Passage en ADM (TOGAF), pour raccourcir le délai de livraison

> Demande du PO, 2026-12-12 : « explique que ça passe en ADM, TOGAF, pour qu'on puisse raccourcir le
> délai de livraison d'une infrastructure de livraison Sluis ».

Ce changement relève de la gouvernance emboîtée de Foyer (`Gouvernance-emboitee.md`, lu sans y
écrire), sur deux de ses boucles :
- **boucle 2, exploitation vers conception** : un changement qui touche l'architecture relance l'ADM,
  et seulement à la bonne phase ;
- **boucle 3, produit vers réseau** : une dépendance entre deux produits, ici Kongruenz et Sluis,
  remonte à la planification commune.

1. **Entrée par la phase H (gestion du changement), reprise à la phase B.**
   - La vision ne change pas : RFC exosquelette côté Kongruenz, ADR-000 côté Sluis. On ne refait donc
     pas la phase A.
   - L'ADM reprend en **B** (métier) : déployer devient un acte consenti par un humain nommé, avec ses
     types de commande et de fait.
   - Puis en **C** (systèmes d'information) : le contrat de ces types dans Kongruenz et la version 2
     du contrat du dépôt cible dans Sluis.
   - Puis en **D** (technologie) : `sluis-mcp` en stdio, l'exécutant sans modèle de langage, le
     substrat en paramètre.
2. **E et F (solution et plan).**
   - Le découpage en stories L.1 à L.5 (ADR-019 de Kongruenz), avec un jalon par substrat : poste-k3d
     d'abord, OVH ensuite.
   - Chaque jalon est ouvert par un événement, jamais par une date.
3. **G (implémentation) et H (changement)** suivent le cycle habituel : rouge, vert, bleu, gates,
   fusion sur CI verte. Les écarts constatés en exploitation reviennent en H.
4. **Chaque phase se ferme par une revue de gate** signée par le PO. Les agents préparent la preuve ;
   ils ne signent pas.

**Ce qui raccourcit le délai de livraison** (hypothèse à mesurer au premier déploiement consenti,
[à confirmer]) :
- **On ne repart pas de la vision.** Trois phases rejouées (B, C, D) au lieu de huit.
- **On réutilise ce qui est prouvé** : le consentement nommé, l'audit signé et chaîné, le terrain k3d
  avec ses gates. Rien n'est réécrit.
- **On lève deux dépendances qui bloquent Sluis** :
  - H2 (environnement GitHub protégé) est remplacée par la vérification d'un fait d'audit ;
  - H1 (projet OVH) n'est plus un préalable à la première livraison, faite sur poste-k3d.
- **On garde un seul circuit pour tous les substrats.** Passer du poste à OVH change l'exécutant et
  ses règles, pas la conception : pas de nouvel ADM à chaque marche.
