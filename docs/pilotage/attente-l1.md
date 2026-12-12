# Attente de la story L.1 : types et contrat du déploiement consenti (ADR-019)

Ce registre est tenu par le fabricant de la story L.1, au même format qu'`attente-associe.md`.
Chaque entrée donne le contexte, deux options et l'option appliquée. Aucun agent ne tranche ici :
le PO décide, puis l'entrée passe en « décidé », avec sa date. L'option appliquée est la plus proche
de l'ADR-019 ; elle est réversible tant qu'aucune entrée d'audit de ces types n'est écrite.

Périmètre de L.1 : les types, leurs charges et le contrat (v0.3.0). Ni domaine, ni cas d'usage, ni
adaptateur, ni exécutant : ce sont les stories L.2 à L.5. Aucun cas d'usage ne traite encore ces
types : soumis à l'OS d'associé, ils sont refusés `type_inconnu` et rien n'est écrit (test
`deploiement_refuse_par_l_associe_sans_ecrire`).

## L1-1 — Liste fermée des applications · tranché par le PO le 2026-12-12 (marqué [à confirmer] jusque-là)

**Décidé le 2026-12-12 par le PO** : « on va tester 2 déploiements, un pour Taginy et un pour
Carnet ». La liste fermée est `kongruenz-tranche`, `taginy`, `carnet` (contrat v0.3.0, exemples
`valide-deploiement-demander-taginy` et `valide-deploiement-autoriser-carnet`). Dépôts locaux des
deux applications d'essai : `/home/user/OpenMajor` (Taginy) et `/home/user/rmm` (Carnet) ; leur dépôt
cible et ce qui y est déployable appartiennent à Sluis (ADR-019 § 4), le contrat ne les nomme pas.

**Contexte d'origine.** ADR-019 § 1 : « l'application, prise dans une liste fermée » ; point ouvert :
« Les applications de la liste fermée et leur dépôt cible : à fixer avec le PO ». La mission de L.1
nommait une seule application, `kongruenz-tranche`, le binaire de l'OS d'associé. Dans le dépôt, ce
binaire s'appelle `kongruenz-monolith` (`apps/kongruenz-monolith`) et son paquet Helm `os-associe`
(`deploiement/applicatif/os-associe`) : l'exécutant (L.4) devra faire la correspondance.

Toute autre application est un ajout au contrat (version mineure), avec ses exemples.

## L1-2 — Noms des commandes de compte rendu · [à confirmer] par le PO

**Contexte.** ADR-019 § 3 : l'exécutant « rend `Appliquee` ou `Echouee` par une commande à son propre
jeton machine ». L'ADR ne nomme pas ces commandes. Le modèle existant : une commande à l'infinitif
produit un fait au participe, une commande par fait (`Proposer` → `Proposee`, `DeciderEscalade` →
`EscaladeDecidee`).

- **Option 1 (appliquée)** : `deploiement.demande.ConstaterApplication` → `Appliquee`,
  `deploiement.demande.ConstaterEchec` → `Echouee`. L'exécutant constate ce que Flux a fait ; le nom
  ne laisse pas croire que Kongruenz applique quoi que ce soit (ADR-019, alternative écartée « un
  module de déploiement qui exécute lui-même »).
- **Option 2** : `deploiement.demande.Appliquer` → `Appliquee`, `deploiement.demande.Echouer` →
  `Echouee`, au plus près du nom des faits, au prix d'un verbe qui semble ordonner l'application.

Les deux autres commandes suivent le modèle sans ambiguïté : `Demander` → `Demandee`, `Autoriser` →
`Autorisee`.

## L1-3 — Le consentement répète la cible · [à confirmer] par le PO

**Contexte.** La précision du PO (ADR-019, point 2) fait du substrat « un champ de la demande et du
consentement », et Sluis ADR-047 (précision, point 3) : « le consentement nomme la cible ». Par
convention (`repli.rs`, attente-noyau A-2), la charge d'un fait est celle de sa commande : l'exécutant
ne lit que `Autorisee`. Une charge d'`Autoriser` qui porte la cible a la forme de celle de
`Demander` ; le schéma (`oneOf`) les jugerait ambiguës. Il faut un discriminant constant, sur le
modèle de `consentement: consentir`.

- **Option 1 (appliquée)** : `Autoriser` porte `demande_id`, `application`, `revision`,
  `environnement`, `substrat` et `autorisation: autoriser`. L'humain consent à une cible écrite, et
  le fait `Autorisee` se suffit pour l'exécutant. L.2 vérifiera que la cible consentie est celle de
  la demande.
- **Option 2** : `Autoriser` ne porte que `demande_id` et `autorisation: autoriser` ; l'exécutant
  relit `Demandee` dans le même flux pour connaître la cible. Charge plus courte, mais le fait
  consenti ne nomme pas ce qu'il autorise.

Le nom du discriminant (`autorisation`, valeur `autoriser`) suit `consentement: consentir` et
`decision: escalader`.

## L1-4 — Motifs d'échec · [à confirmer] par le PO

**Contexte.** La mission demande un `motif` pris dans une énumération fermée et en donne quatre
exemples : `revision_introuvable`, `reconciliation_echouee`, `point_irreversible`,
`substrat_different`. J'en ai ajouté deux, tirés des ADR : `chaine_rompue` (l'exécutant vérifie la
signature et le chaînage de `Autorisee` avant d'agir, ADR-019 § 3) et `depot_non_conforme` (Sluis
ADR-047 § 4 : conformité du dépôt à ADR-034).

- **Option 1 (appliquée)** : les six motifs.
- **Option 2** : les quatre de la mission seulement ; un refus de l'exécutant avant d'agir (chaîne
  rompue, dépôt non conforme) ne laisse alors pas de fait, seulement un journal de l'exécutant.

## L1-5 — Portées du registre d'habilitations · pour L.2, [à confirmer] par le PO

**Contexte.** Les portées exigées ne sont déclarées ni au contrat ni au noyau : le noyau ne fournit
que la forme d'une portée (`forme_portee`, qui admet `.`, `:`, `_`, `-`) et la revérification
(`relire_et_verifier`) ; la table type → portée vit dans le cas d'usage (`portee_exigee`,
`associe-application/src/service.rs`). Elle relève donc de L.2 : je ne l'ai pas codée.

Ce que L.2 doit poser :

- `Demander` : portée de l'agent demandeur ; `Autoriser` : portée par environnement, **humain
  seulement** ; `ConstaterApplication` et `ConstaterEchec` : portée de l'exécutant, jeton machine.
- `Exigence.personne_seulement` est aujourd'hui `true` en dur dans `ServiceAssocie::executer`. Pour
  le déploiement il doit valoir `true` pour `Autoriser` seulement : une demande d'agent n'est pas
  refusée, elle reste `Demandee` (ADR-019 § 2) ; un compte rendu vient d'un `Service`. Il faudra
  aussi décider si une demande portée par une personne est acceptée.
- Le nom de chaque portée :
  - **Option 1 (la plus proche de l'ADR-019 et de la mission, à appliquer en L.2)** :
    `deploiement:demander`, `deploiement:autoriser:<env>` (`dev`, `staging`, `production`),
    `deploiement:rendre-compte` ;
  - **Option 2** : la forme pointée de l'associé (`associe.rfc.proposer`) :
    `deploiement.demande.demander`, `deploiement.demande.autoriser.<env>`,
    `deploiement.demande.rendre_compte`.
- Les jetons machine avec portée (agent demandeur, exécutant) se déclarent dans Keycloak (ADR-019,
  conséquences) ; noms des claims : ADR-012 § 5.

## L1-6 — Flux au contrat, projection reportée · pour L.2 et L.3, [à confirmer] par le PO

**Contexte.** `FluxType` reçoit `deploiement.demande` en v0.3.0 : sans lui, ni `Accuse` ni
`Verification` ne décrivent une demande, et l'exécutant ne peut pas faire vérifier la chaîne de
`Autorisee` par `GET /v1/audit/{flux_type}/{flux_id}/verification` (ADR-019 § 3). En revanche, je
n'ai étendu ni `Fait.etat` ni `Fait.role` : la vue d'un fait de déploiement (états `demandee`,
`autorisee`, `appliquee`, `echouee` ; rôle de l'agent et de l'exécutant, qui ne sont pas des
associés) relève de la projection.

- **Option 1 (appliquée)** : L.1 n'ajoute que le flux. La projection de l'associé refuse un fait de
  déploiement (`Illisible`, compté ; non prouvé par un test, aucun fait de déploiement n'étant
  écrit avant L.2). La vérification, qui ne fait que rejouer une chaîne, reconnaît le flux ; tant
  qu'aucun cas d'usage n'écrit, elle rend une chaîne vide intacte (attente-associe B-7 ; test
  `flux_de_deploiement_vide_et_intact`, au niveau du cas d'usage, pas de la route HTTP).
- **Option 2** : ajouter dès L.1 les quatre états et deux rôles (`agent`, `executant`) à `Fait`. Cela
  fixe au contrat des noms de rôle qu'aucun ADR ne donne.

## L1-7 — Le bus d'un type

**Constat, sans arrêt.** Le noyau ne porte pas de champ « bus » : le bus d'un type est le genre de
son vocabulaire (`Vocabulaire::est_commande`). Les quatre commandes, en `opcon.commande`, passent
par le bus de commandes ; les quatre faits, en `opcon.evenement`, par le bus d'événements. Le test
`les_huit_types_du_deploiement_sont_opcon` le vérifie pour chacun, avec sa version (1) et son type
parent (`kongruenz.opcon.Commande`, `kongruenz.opcon.Evenement`).

## L1-8 — Nom du champ d'identifiant de la demande · [à confirmer] par le PO

**Contexte.** La mission nomme le champ `demande`. Le modèle existant nomme l'identifiant d'un objet
`<objet>_id` (`proposition_id`, `conflit_id`), et `Reference` ou `sujet` désignent ailleurs autre
chose qu'un UUID. L'identifiant est choisi par celui qui dépose `Demander` (comme `proposition_id`
par celui qui propose) ; il devient l'identifiant du flux `deploiement.demande`. Renommer après
acceptation du contrat serait une rupture (ADR-013 § 5).

- **Option 1 (appliquée)** : `demande_id`, sur le modèle de `proposition_id`.
- **Option 2** : `demande`, le nom de la mission.

