---
livrable: product-brief
projet: Kongruenz, OS d'entité (l'entité et ses organes), au-dessus de l'OS d'associé
persona: 01-analyste (BMAD, TOGAF phase A)
version: 0.1
date: 2026-12-20
redige_par: agent (rôle conception-bmad, persona 01-analyste)
sources:
  - intention du PO du 2026-12-20 (OS d'entité ; structure de départ ASBL de droit belge, à valider par un juriste)
  - PROJET.md, section Arbitrages, lignes « Acceptation de la tranche », « Structure juridique de départ », « OS d'entité » (état au 2026-12-20)
  - docs/domaine/cadrage-structure-juridique.md (note de veille du 2026-12-20, sources numérotées [1] à [41])
  - docs/sources/2026-12-10-rfc-exosquelette.md (« Entités et rôles », « Ordre de construction », « Veille réglementaire », « Points à décider et à valider »)
  - docs/sources/2026-12-12-synthese-conversation.md (l. 49, 69 à 73, 88)
  - docs/lettre-de-mission.md (« Recherche du domaine »)
  - docs/conception/01-product-brief.md, 02-prd.md, 03-architecture.md (tranche close le 2026-12-20)
  - docs/conception/inventaire-modules-retires.md ; docs/domaine/glossaire-propose.md ; ADR-012, ADR-013
signature_humaine:
  nom: —
  role: PO
  date: —
statut: VALIDÉ par le PO le 2026-12-20, v0.2 (décisions ci-dessous, § « Décisions du PO »)
---

# Product Brief : l'OS d'entité de Kongruenz (v0.1)

*Livrable de l'Analyste · TOGAF phase A (Vision). Ce brief propose ; il ne tranche rien. Les champs
que ni le PO ni les sources ne tranchent sont marqués `[hypothèse à valider]`. Toute règle de droit
est **nommée, sourcée et non codée** ; son statut reprend celui de la note de veille
(`docs/domaine/cadrage-structure-juridique.md`) sans le relever : « vérifié » (lu sur la page
officielle citée par la note), « à confirmer », « non trouvé ». Les numéros `[n]` renvoient à la
section 6 de cette note. Rien ici n'est un avis juridique.*

## Décisions du PO (2026-12-20)

Toutes les options recommandées sont retenues :

- **Q1** : la tranche est close (16 stories acceptées), une porte `release` s'ouvre au tag de clôture.
- **Q2** : la contradiction avec la RFC (« Ordre de construction » point 6, « Règle de décision ») est levée **pour la structure seule** ; les règles de droit restent nommées, sourcées et non codées.
- **Q3** : un seul OS d'entité ; le « conseil » de la RFC est l'organe d'administration de l'ASBL.
- **Q4** : la désignation de l'organe qui tranche le silence est enregistrée ; dans cette release, le silence ne tranche rien.
- **Q5** : une personne mandatée nommée constate le résultat d'une décision et la clôt.
- **Q6** : l'entité est le parent, ses organes sont les filles, sur le plafond d'habilitation existant (ADR-012).
- **Q7** : « associé » reste le rôle de l'OS livré ; « membre » et « administrateur » sont des qualités dans l'entité ; le contrat livré ne change pas.
- **Q8** : l'identité stable de l'entité entre au MVP ; la transformation de forme n'y entre pas.
- **Q9** : les personnes sont désignées par un identifiant opaque, sur des données fictives.
- **Q10** : seule la forme « Belgique / ASBL » est portée ; la décision du 2026-12-12 « établissement en France » est remplacée.

## 0. Statut du cadrage et contradictions à lever

L'arbitrage « OS d'entité » du registre (`PROJET.md`, section Arbitrages) est **toujours en
attente** au moment de ce brief. Le cadrage ci-dessous suit la recommandation qui y est posée
(« structure seule, règles de droit marquées et non codées ») ; c'est une **proposition**, pas une
décision. Elle se heurte à trois sources, que le PO lève ou maintient (questions Q1 et Q2, § 19) :

1. **RFC exosquelette, « Ordre de construction », point 6** : « Les OS d'entité (coopérative,
   conseil), après le cadrage réglementaire. » Le cadrage réglementaire n'est pas fait : le glossaire
   du domaine est partiel (`docs/domaine/glossaire-propose.md`, aucune règle de droit français), et
   le droit belge n'a encore **aucun** glossaire dans le dépôt.
2. **RFC, « Règle de décision »** : « Rien n'est adopté tant que les points à valider avec un juriste
   n'ont pas reçu de réponse. »
3. **Lettre de mission et brief de la tranche** (§ 9 et § 12) : l'OS d'entité y est hors
   périmètre. La tranche est close par le PO le 2026-12-20 ; la porte qui accueille ce travail
   (`release` après le tag de clôture, ou une épopée de `nouveau`) n'est pas tranchée (Q1).

La structure juridique de départ (ASBL de droit belge, retenue par le PO le 2026-12-20) **rouvre**
la décision du 2026-12-12 « établissement en France » et remplace, pour l'entité de départ, la
« SARL au régime SCOP qui fait CAE » de la RFC (« Entités et rôles ») et de la synthèse (l. 69).
Elle reste **à valider par un juriste** (registre, ligne « Structure juridique de départ »).

## 1. Vision

Donner aux deux associés un **OS de leur structure elle-même** : l'entité, ses organes, ses membres
et leurs mandats, et le cycle d'une décision d'organe, chaque fait tracé dans l'audit chaîné et
signé déjà livré, **sans qu'aucune règle de droit ne soit codée** avant d'avoir été validée.

## 2. Stakeholders

| Qui | Rôle dans cette release |
|---|---|
| Les deux associés (l'un est PO) | membres fondateurs de l'entité de départ et, à deux, les seuls administrateurs `[hypothèse à valider]` ; le PO relit et tranche |
| Un juriste (notaire, guichet d'entreprises, SPF Économie ou conseil) | valide la forme, puis les règles de droit nommées ici ; tant qu'il ne l'a pas fait, rien de juridique n'est codé |
| L'agent (pilote Foyer) | propose et construit ; ne consent, n'accepte, ne vote ni ne signe jamais seul |
| Un agent lecteur de veille | lit des textes, propose une issue sur une règle nommée ; aucun droit d'action |
| Un futur membre | n'existe pas encore ; son arrivée est un cas à porter, pas à régler (§ 12) |

Personne ne finance hormis le temps des associés et le coût du modèle (§ 18).

## 3. Drivers business

- **Une personne morale porte le risque** (demande du PO du 2026-12-20, note § 1). Une ASBL a des
  organes dont les décisions engagent la structure ; les associés doivent pouvoir dire, preuve à
  l'appui, quel organe a décidé quoi, quand, et avec quel mandat.
- **La forme va changer.** La note décrit un pivot possible de l'ASBL vers une société coopérative
  agréée comme entreprise sociale, avec continuité de la personne morale (art. 14:37 à 14:45 CSA,
  [40]). L'entité doit garder son identité à travers un changement de forme (note § 4).
- **Le droit change** (RFC, « Veille réglementaire ») : une règle se révise dans une nouvelle
  version, l'ancienne est conservée ; il faut donc d'abord savoir **où** une règle s'accrochera,
  avant de l'écrire.
- **Ordre de construction de la RFC** : le noyau, le terrain, le socle Helm et l'OS d'associé
  existent ; l'OS d'entité est le point 6.

## 4. Problème

L'OS d'associé livré dans la tranche sait qu'un associé consent, objecte, signale un conflit ou
propose une RFC, et que la personne qui tranche une escalade est nommée. Il ne sait pas :

- **au nom de quelle entité** cet associé agit, ni dans **quel organe** ;
- **qui est membre** de l'entité et **qui détient un mandat** d'administrateur, depuis quand et
  jusqu'à quand ;
- qu'une **décision d'organe** (pas une RFC entre associés) a été proposée, votée par les personnes
  mandatées, et que son résultat a été constaté par une personne nommée ;
- où accrocher plus tard une règle de droit (quorum, majorité, convocation) sans la coder
  aujourd'hui.

Le plafond de l'entité existe déjà dans le noyau (`Plafonds { role, entite }`, ADR-012, point 3),
mais c'est une constante de politique (`Niveau(3)` dans `modules/associe`) : aucune entité ne le
porte.

## 5. Proposition de valeur

Ce que l'OS d'entité apporte aux deux associés et que l'OS d'associé n'apporte pas :

1. **Une entité nommée et stable**, avec un identifiant opaque qui survit à un changement de forme
   juridique ; la forme (ici « Belgique / ASBL ») est un attribut versionné, pas l'identité.
2. **Des organes et leurs compositions tracés** : qui est membre, qui est administrateur, par quel
   mandat, chaque entrée et chaque sortie étant un fait signé de l'audit chaîné. La synthèse
   (l. 49) l'annonce déjà pour les associés : « la liste des associés est un registre signé dans la
   chaîne ».
3. **Le cycle d'une décision d'organe** (proposée, voix exprimées, résultat constaté, close),
   rejouable : on sait toujours qui a voté quoi, sous quel mandat, et qui a constaté le résultat.
4. **Le principe « une entité fille peut durcir une règle de son parent, jamais l'affaiblir »**
   rendu exécutable sur un paramètre **non juridique** déjà présent : le plafond d'habilitation.
5. **Une liste des règles de droit nommées** (§ 10ter), chacune avec sa source et son statut, que
   l'agent de veille peut lire et que les gates tiennent à jour, sans qu'aucune ne soit codée.

## 5bis. Marché et besoin

Sans objet pour cette release : l'OS d'entité est un outil interne de la structure, pas un produit
vendu. La vente d'un SaaS par l'ASBL est une question de la structure, traitée en § 15 (risques)
et par le juriste.

- **Premier client réel** : l'entité des deux associés elle-même.
- **Test de vérité** : les deux associés rejouent, sur données fictives, la constitution de
  l'entité, la nomination des administrateurs et une décision d'organe. Tant que ce n'est pas fait,
  le besoin reste `[hypothèse à valider]`.
- **Mode de diffusion** : communauté (AGPL-3.0-or-later, comme le reste de Kongruenz).

## 6. Personas

| Persona | Objectif | Frustration actuelle |
|---|---|---|
| **Associé, membre fondateur** | inscrire l'entité, en être membre, voir qui est membre et depuis quand | l'entité n'existe nulle part dans Kongruenz ; seul l'associé y existe |
| **Associé, administrateur** | proposer une décision de l'organe d'administration, voter, constater le résultat, et savoir que la trace tient | une décision d'organe n'a ni émetteur prouvé ni rejeu |
| **Futur membre** | être admis, puis éventuellement mandaté, avec une trace de chaque étape | la règle d'arrivée est « laissée au domaine et au conseil » (synthèse, l. 49), sans lieu où la porter |
| **Juriste lecteur** | lire, règle par règle, ce que l'OS est censé appliquer, avec la source et la version, et voir que rien n'est appliqué tant qu'il n'a pas validé | aucune liste des règles du droit belge dans le dépôt |
| **Agent lecteur de veille** | rattacher un changement de texte à une règle nommée et ouvrir une issue | aucune règle n'a d'identifiant stable où se rattacher ; il n'a et n'aura aucun droit d'action |

## 7. Capacités métier requises

Ordonnées de la plus réversible à la moins réversible :

1. **Lire** l'entité, ses organes, ses membres, ses mandats et ses décisions (vue en lecture seule).
2. **Inscrire une entité** (identifiant opaque, forme juridique en attribut versionné, données
   fictives).
3. **Admettre et retirer un membre** ; **ouvrir et clore un mandat** dans un organe.
4. **Conduire une décision d'organe** : proposer, exprimer une voix (seuls les mandatés de l'organe,
   seuls des humains), constater le résultat par une personne mandatée nommée, clore. L'OS
   **enregistre et trace** ; il **ne calcule pas** la validité (ni quorum, ni majorité).
5. **Durcir sans affaiblir** : un organe (fille) peut fixer un plafond plus strict que celui de
   l'entité (parent), jamais plus lâche.
6. **Nommer une règle de droit** dans la liste des règles (identifiant, source, statut, version),
   sans effet sur le comportement de l'OS.

La transformation de forme (ASBL vers société coopérative) n'est **pas** une capacité de cette
release (§ 12) : seule l'identité stable qui la rendra possible est posée.

## 8. Glossaire métier (ubiquitous language DDD)

**Statut : glossaire de départ, proposé, non validé.** Chaque terme juridique est sourcé depuis la
note de veille, avec son statut ; aucun ne fait loi dans le code tant qu'un juriste ne l'a pas
validé. Le livre 9 du CSA (les ASBL) **n'a pas été lu** par la note [21] : tout terme qui en
relèverait est à confirmer.

### 8.1 Termes juridiques (droit belge)

| Terme | Définition de travail | Source | Statut |
|---|---|---|---|
| **CSA** | Code des sociétés et des associations, texte consolidé Justel à jour au 03/12/2026 | [21] | vérifié (page tronquée à l'art. 6:65 ; livres 8, 9 et 14 non lus) |
| **ASBL** | association sans but lucratif ; personne morale ; au moins deux membres (art. 1:2) | [21] | vérifié pour l'art. 1:2 ; livre 9 à confirmer |
| **Membre** | personne qui compose l'ASBL ; au moins deux (art. 1:2) | [21] | vérifié (minimum) ; admission, retrait, droits : non trouvé |
| **Assemblée générale** | organe qui réunit les membres ; la note l'appelle « assemblée des membres » (§ 4) | note § 4 | nom légal et compétences à confirmer (livre 9 non lu) |
| **Organe d'administration** | organe qui administre l'ASBL ; deux administrateurs suffisent tant qu'il y a moins de trois membres (art. 9:5) | [38] | à confirmer (source secondaire) |
| **Administrateur** | membre de l'organe d'administration ; responsable de ses fautes, avec des plafonds selon la taille, sans plafond pour faute grave, faute légère habituelle ou fraude (art. 2:56 à 2:58) | [21] | vérifié |
| **Mandat** | fonction d'administrateur ; gratuit en droit et en fait, sinon présomption d'activité indépendante (AR n° 38, non lu) | [34] | à confirmer pour la présomption ; durée et révocation : non trouvé |
| **Avantage patrimonial** | interdit, direct ou indirect, aux membres et aux administrateurs ; toute opération contraire est nulle (art. 1:2, 1:4) | [21] | vérifié |
| **Moniteur belge (publication)** | publication des statuts aux annexes : 177,27 € TVAC par voie électronique ; chaque modification ultérieure, comme un changement d'administrateurs, 166,25 € TVAC | [22] | vérifié |
| **Greffe du tribunal de l'entreprise** | lieu du dépôt de l'acte constitutif sous seing privé, sans notaire | [23] | vérifié pour 2024-2025 |
| **BCE** | Banque-Carrefour des Entreprises ; inscription par le même formulaire que le dépôt | [23] [24] [25] | gratuité à confirmer |
| **Registre UBO** | registre des bénéficiaires effectifs ; confirmation annuelle obligatoire ; amendes de 250 € à 50 000 € | [29] | vérifié ; gratuité non affirmée |
| **Comptes annuels (petite ASBL)** | déposés au greffe, sans frais au barème 2024 ; à la BNB, de 67 € à 159,50 €, au-delà des critères de la petite association | [23] [26] [27] | 2026 à confirmer pour le greffe |
| **Impôt des sociétés / des personnes morales** | une ASBL dont l'activité principale est la vente d'un SaaS relève de l'impôt des sociétés, au test en quatre questions du SPF Finances | [30] | test vérifié ; art. 182 CIR 92 non lu |
| **Transformation** | passage d'une ASBL en société coopérative, avec continuité de la personne morale (art. 14:37 à 14:45) | [40] | vérifié sur l'avis CNC 2024/01 ; livre 14 non lu |
| **Société coopérative agréée comme entreprise sociale** | seule forme cible possible de la transformation d'une ASBL (art. 8:5) | [33] [40] | vérifié sur l'avis CNC et le SPF Économie |
| **Réserve indisponible** | réserve où est versé l'actif net de l'ASBL transformée ; aucune modification des statuts ne la rend disponible | [40] | vérifié sur l'avis CNC |
| **Quorum, majorité, convocation, vote électronique** | règles de délibération des organes d'une ASBL | — | non trouvé : aucun contenu belge dans la note ; à confirmer (livre 9 non lu) |

### 8.2 Termes du domaine Kongruenz (non juridiques)

| Terme | Définition de travail | Source | Statut |
|---|---|---|---|
| **OS d'entité** | module Kongruenz complet (domaine, cas d'usage, adaptateurs) qui porte l'entité et ses organes | RFC « Entités et rôles » | brouillon |
| **Entité** | la personne morale vue par l'OS : un identifiant opaque stable, une forme juridique en attribut versionné | proposé ici | `[hypothèse à valider]` |
| **Forme juridique** | couple pays / type (ici « Belgique / ASBL »), feuille de l'arbre de paquets de la note (§ 4) | note § 4, synthèse l. 71 | brouillon |
| **Organe** | instance de l'entité qui décide (ici : assemblée générale, organe d'administration) | note § 4 | composition légale à confirmer |
| **Qualité de membre** | lien daté entre une personne (désignée par un identifiant opaque) et l'entité | proposé ici | `[hypothèse à valider]` |
| **Décision d'organe** | proposition soumise à un organe, voix des mandatés, résultat constaté, clôture | proposé ici | `[hypothèse à valider]` |
| **Résultat constaté** | le résultat (adoptée, rejetée, sans suite) déclaré par une personne mandatée nommée ; l'OS ne le calcule pas | proposé ici | `[hypothèse à valider]` |
| **Organe désigné** | l'organe qui tranche quand le silence n'est pas rompu (RFC, « Règle de décision ») | RFC | sa place est la question Q4 |
| **Entité fille / parent** | une fille peut durcir une règle de son parent, jamais l'affaiblir ; le plafond effectif est le plus strict de la chaîne | RFC, phase préliminaire ; synthèse l. 71 et 73 | brouillon |
| **Plafond effectif** | `min(plafond du rôle, plafond de l'entité)` | ADR-012, point 3 | accepté |
| **Règle nommée** | règle de droit identifiée, sourcée et versionnée dans la liste du § 10ter, sans effet sur le code | proposé ici | `[hypothèse à valider]` |
| **Associé** | le rôle de l'OS livré dans la tranche ; correspondance avec « membre » et « administrateur » : question Q7 | brief de la tranche | sens juridique à confirmer |

## 9. Bounded contexts pressentis (DDD)

| Contexte | Contenu | Où |
|---|---|---|
| **Noyau** (existant) | enveloppe, bus, audit chaîné signé, vérification des jetons, plafond le plus strict | `crates/kongruenz-kernel` et adaptateurs |
| **Rôle d'associé** (existant) | inchangé ; peut citer l'entité au nom de laquelle il agit `[hypothèse à valider]` | `modules/associe` |
| **Entité** (nouveau) | entité, organes, qualités de membre, mandats, décisions d'organe, plafond de l'entité et de ses organes | `modules/entite` `[hypothèse à valider : nom, et un seul OS ou deux, Q3]` |

La liste des règles nommées n'est pas un contexte : c'est une **donnée versionnée du dépôt**, sans
moteur (le moteur de règles par juridiction reste hors périmètre, `inventaire-modules-retires.md`).

## 10. Invariants métier critiques

Seuls des invariants **structurels**, pas juridiques, candidats à coder :

1. Une voix, une proposition ou un constat de résultat d'organe n'est accepté que d'un **acteur
   humain** (nature `Personne`, ADR-012 point 4) ; un jeton d'agent est refusé, même avec la portée.
2. Seule une personne qui détient un **mandat ouvert dans cet organe** à la date de la voix peut
   voter dans cet organe ; une personne sans qualité de membre ne peut pas être mandatée dans
   l'assemblée générale `[hypothèse à valider : lien membre et assemblée]`.
3. Une personne exprime **au plus une voix** par décision ; un doublon n'a pas de second effet
   (idempotence, DoD 5 de la tranche).
4. Une décision **close** n'accepte plus de voix ; son résultat constaté ne se modifie pas, une
   correction est un nouveau fait.
5. Une fille ne peut pas **affaiblir** le plafond de son parent : le plafond d'un organe est au plus
   celui de l'entité ; une tentative plus lâche est refusée.
6. L'identifiant d'une entité ne change jamais ; un changement de forme est un nouveau fait sur la
   même entité, l'ancienne forme reste lisible.
7. Chaque fait de l'entité (inscription, membre, mandat, décision) laisse une **entrée d'audit
   chaînée et signée**, et la chaîne se vérifie par rejeu.
8. Aucune charge en texte libre ; aucun nom de personne ni donnée réelle : identifiants opaques,
   données fictives.

## 10bis. Flux multi-acteurs

| Capacité | Initiateur | Validateur | Consommateur | Workflow |
|---|---|---|---|---|
| Inscrire l'entité | un associé | l'autre associé consent explicitement `[hypothèse à valider]` | audit, vue | commande → droits → fait signé → audit → vue |
| Admettre un membre | un administrateur | constat par une personne mandatée nommée | audit, vue, OS d'associé | décision d'organe → résultat constaté → fait « membre admis » |
| Ouvrir un mandat | un administrateur | décision de l'organe compétent, constatée | audit, vue | idem ; organe compétent à confirmer (livre 9) |
| Décision d'organe | un mandaté | les mandatés votent ; un mandaté nommé constate | audit, vue | proposée → voix → résultat constaté → close |
| Durcir un plafond | un mandaté de l'organe fille | le domaine refuse tout affaiblissement | noyau (plafond effectif) | commande → contrôle « plus strict ou égal » → fait |
| Rattacher une veille | agent lecteur | un humain tranche | liste des règles nommées | issue ouverte → décision humaine → nouvelle version de la règle |

## 10ter. Règles de droit nommées, non codées dans cette release

Chaque ligne est une règle **nommée** : elle a un identifiant, une source et un statut. Aucune n'est
codée ; elle attend un juriste, puis un arbitrage du PO, puis une story avec ses tests.

| Règle | Contenu, tel que la note le rapporte | Source | Statut |
|---|---|---|---|
| asbl-deux-membres | au moins deux membres (art. 1:2 CSA) | [21] | vérifié par la note ; non codé, juriste à confirmer |
| asbl-deux-administrateurs | deux administrateurs suffisent sous trois membres (art. 9:5) | [38] | à confirmer (source secondaire) |
| asbl-sans-avantage-patrimonial | aucun avantage patrimonial aux membres ni aux administrateurs ; nullité (art. 1:2, 1:4) ; note § 4 : garde sur tout flux vers un membre | [21] | vérifié par la note ; non codé, juriste à confirmer |
| asbl-responsabilite-administrateurs | plafonds de responsabilité selon la taille, sauf faute grave, faute légère habituelle, fraude, solidarité fiscale et TVA (art. 2:56 à 2:58) | [21] | vérifié par la note ; non codé, juriste à confirmer |
| asbl-mandat-gratuit | mandat gratuit en droit et en fait ; présomption d'indépendant si rémunéré dans une ASBL à l'impôt des sociétés | [34] | à confirmer (AR n° 38 non lu) |
| asbl-quorum | quorum de délibération de l'assemblée générale et de l'organe d'administration | — | non trouvé ; à confirmer (livre 9 non lu) |
| asbl-majorites | majorités requises par décision | — | non trouvé ; à confirmer (livre 9 non lu) |
| asbl-convocation | forme, délai et contenu de la convocation | — | non trouvé ; à confirmer (livre 9 non lu) |
| asbl-vote-electronique | conditions du vote électronique en assemblée | RFC, « À valider avec un juriste » | non trouvé pour la Belgique ; à confirmer |
| asbl-publication-moniteur | publication des statuts et de chaque modification, dont le changement d'administrateurs | [22] | tarifs vérifiés ; obligations à confirmer (livre 9 non lu) |
| asbl-comptes-annuels | dépôt annuel au greffe ou à la BNB selon la taille | [23] [26] [27] | barème 2026 du greffe à confirmer |
| asbl-ubo | inscription et confirmation annuelle au registre UBO | [29] | vérifié par la note ; non codé, juriste à confirmer |
| asbl-impot-saas | vente d'un SaaS comme activité principale : impôt des sociétés | [30] | test vérifié ; art. 182 CIR 92 à confirmer |
| asbl-transformation-sc | transformation en SC agréée entreprise sociale, continuité de la personne morale, réserve indisponible (art. 14:37 à 14:45, 8:5) | [40] | majorité en AG et nombre d'actionnaires : non trouvé ; à confirmer |
| traces-et-effacement | droit applicable aux traces d'activité des personnes dans l'audit, et à leur effacement | RFC, « À valider avec un juriste » | à confirmer |

## 11. Fonctionnalités MVP

Tranche mince, **la structure seule**, sur données fictives et sur le terrain déjà livré :

1. **Entité** : inscrire une entité fictive de forme « Belgique / ASBL » ; identifiant opaque,
   forme en attribut versionné.
2. **Organes** : l'entité porte deux organes, l'assemblée générale et l'organe d'administration ;
   chacun a un plafond d'habilitation au plus égal à celui de l'entité.
3. **Membres et mandats** : admettre, retirer un membre ; ouvrir, clore un mandat d'administrateur ;
   chaque fait signé et audité.
4. **Décision d'organe** : proposer, voter (mandatés humains), constater le résultat (personne
   mandatée nommée), clore ; aucune règle de validité calculée.
5. **Durcir sans affaiblir** : un organe peut durcir le plafond de l'entité ; l'affaiblir est refusé.
6. **Liste des règles nommées** (§ 10ter) dans le dépôt, tenue par le gate `a-confirmer`.
7. **Contrat** : types de commandes et de faits à schéma fermé dans `docs/contrat/` (ADR-013),
   lecture en vue.

**Exclu de cette release** :

- toute règle de droit : quorum, majorités, convocation, vote électronique, publications au
  Moniteur, comptes annuels, obligations UBO, interdiction d'avantage patrimonial, minimum de
  membres et d'administrateurs, gratuité des mandats (§ 10ter : nommées, non codées) ;
- le moteur de règles par juridiction et l'arbre de paquets (monde, pays, type, sous-type) ;
- la transformation de forme (ASBL vers société coopérative) et les règles d'avant et d'après ;
- les formes françaises (SAS, SARL, SCOP, CAE) et toute autre forme belge (SRL, SC) ;
- la règle du silence (qui tranche quand personne ne rompt le silence), en dehors de l'enregistrement
  de l'organe désigné si le PO le retient (Q4) ;
- les régimes de majorité et le dépouillement repris de `koprogo` (`inventaire-modules-retires.md`) ;
- les flux d'argent vers un membre, la comptabilité, la facturation du SaaS ;
- toute donnée réelle (membres, mandats, statuts), le chiffrement par personne et l'effacement par
  destruction de clé ;
- le vote entre entités et la fédération.

## 12. Fonctionnalités post-MVP

- Coder une règle de droit, **une par story**, après validation du juriste et arbitrage du PO ;
  chaque règle cite source, date et version, l'ancienne version est conservée (RFC, « Veille
  réglementaire »).
- La règle du silence et l'organe désigné, si le PO ne les met pas en MVP.
- La transformation de forme et la réserve indisponible ([40]).
- L'arrivée d'un troisième membre et son effet sur la composition de l'organe d'administration
  (règle asbl-deux-administrateurs).
- Le moteur de règles versionné par juridiction et les autres formes (note § 4).
- Qui rechiffre les preuves vers un nouveau membre (synthèse, l. 49 et 88).

## 13. Dimensionnement projet

| Dimension | Valeur estimée |
|---|---|
| Bounded Contexts | 1 nouveau (Entité), 2 existants (Noyau, Rôle d'associé) |
| Entités domain estimées | 6 (Entité, Organe, QualitéDeMembre, Mandat, DécisionD'organe, Voix) |
| Endpoints API estimés | 8 à 10 (inscrire, admettre, retirer, ouvrir et clore un mandat, proposer, voter, constater, durcir, lire) `[hypothèse à valider]` |
| Catégorie projet | Micro (1-3 BC) |

## 14. Contraintes

- **Juridique** : rien de juridique n'est codé avant la validation du juriste (registre, ligne
  « Structure juridique de départ » ; lettre, « Recherche du domaine »).
- **Données** : fictives seulement ; personnes désignées par identifiant opaque ; membres et mandats
  vivent dans une chaîne immuable, d'où la question des traces et de leur effacement (règle
  traces-et-effacement, § 10ter), à porter au juriste avant toute donnée réelle.
- **Aucun nom de personne** dans le dépôt, public.
- **Stack** : celle de la tranche (Rust, noyau, bus en mémoire, audit chaîné, Keycloak, OpenBao,
  PostgreSQL) ; aucune dépendance hors `ADR-016-dependances-par-lot.md` sans arbitrage.
- **Contrat** : nouveaux types à schéma fermé (ADR-013) ; une rupture du contrat de l'OS d'associé
  serait un point irréversible.
- **Gates** : ceux de `AGENTS.md`, inchangés ; le binaire de tranche borné (V5) ne connaît pas
  encore le nouveau module : son entrée est un arbitrage du PO (architecte).
- **Une seule porte de construction à la fois** (Foyer, `pilote/signaux.md`) : Q1.

## 15. Risques

| # | Risque | Probabilité | Impact | Mitigation |
|---|---|---|---|---|
| R1 | **ASBL et vente d'un SaaS** : impôt des sociétés si c'est l'activité principale [30] ; aucun avantage patrimonial aux membres [21] ; les associés ne sont payés que contre des prestations réelles au juste prix, et un mandat rémunéré les présume indépendants [34] | haute | haut (modèle économique des associés) | hors de l'OS : question au juriste ; l'OS ne code aucun flux d'argent |
| R2 | **Pivot futur vers une coopérative agréée** : seule cible possible, la SC agréée comme entreprise sociale ; l'actif net, logiciel compris s'il est à l'actif, est verrouillé en réserve indisponible [40] | moyenne | haut (irréversible) | identité d'entité stable dès le MVP ; transformation hors MVP ; décision des associés avant tout actif |
| R3 | **Résidence des associés et siège de direction effective** : ils déterminent pays d'imposition et d'affiliation sociale ; rien n'a été recherché (note § 5, point 12) | inconnue | haut (peut invalider le choix du pays) | juriste avant la constitution ; l'OS ne suppose aucun pays hors de l'attribut de forme |
| R4 | **Aucun glossaire du droit belge validé dans le dépôt** ; livre 9 du CSA non lu ; plusieurs points en source secondaire | certaine | haut à terme | structure seule ; règles nommées, non codées (§ 10ter) ; données fictives |
| R5 | **Contradiction avec la RFC** (ordre de construction, règle de décision) | certaine | moyen (doctrine) | Q2 : le PO lève ou maintient ; ce brief ne l'adopte pas |
| R6 | **Deux membres, deux administrateurs** : les deux organes ont la même composition et un partage à un contre un est possible ; sans règle de silence, une décision peut rester sans suite | haute | moyen | l'OS constate « sans suite » sans trancher ; Q4 et Q5 |
| R7 | **Collision de vocabulaire** entre « associé » (OS livré, une voix ACI) et « membre » ou « administrateur » (droit belge) | haute | moyen (contrat) | Q7 ; aucun renommage du contrat livré sans arbitrage |
| R8 | **Données personnelles dans une chaîne immuable** (membres, mandats) | moyenne | haut dès les données réelles | identifiants opaques, données fictives ; règle traces-et-effacement au juriste |
| R9 | **Une règle de droit se glisse dans le code** sous couvert de structure (par exemple « deux membres minimum ») | moyenne | moyen | critère S6 : aucune règle de § 10ter n'a de test qui l'applique ; revue du validateur |
| R10 | **Charge de maintenance** : un OS de plus à tenir à deux | haute | moyen | un seul OS d'entité (Q3, option recommandée) ; sobriété de la RFC |

## 16. Principes d'architecture

- Explicit Architecture (Graça), DDD au centre ; `*-domain` sans infrastructure (ADR-002).
- Le module d'entité dépend du noyau, jamais l'inverse ; l'OS d'associé ne dépend pas de l'OS
  d'entité `[hypothèse à valider]`.
- Ce qui a des droits ne lit pas de texte libre ; ce qui lit du texte libre (agent de veille) n'a
  aucun droit.
- Un agent ne consent, n'accepte, ne vote ni ne signe jamais seul.
- Une entité fille peut durcir une règle de son parent, jamais l'affaiblir.
- Une règle de droit n'entre dans le code que par une story, sourcée, versionnée, testée ; l'ancienne
  version est conservée.
- Chaque règle a un test ; un critère sans test ne compte pas.
- AGPL-3.0-or-later.

## 17. Métriques de succès

Chaque critère est prouvé par un gate de `AGENTS.md` rejoué par `harness/ci.sh` ; aucun ne suppose
une constante légale.

| # | Critère | Gate |
|---|---|---|
| S1 | Le cycle complet d'une décision d'organe (proposée, deux voix, résultat constaté, close) laisse ses entrées dans l'audit chaîné, et le rejeu de la chaîne est intact ; une retouche est détectée | `unit` ; scénario lié dans `doc-vivante` |
| S2 | Une voix, une proposition ou un constat émis par un jeton d'agent est refusé, même avec la portée ; un mutant déclaré qui lèverait ce refus est tué | `unit`, `mutants` |
| S3 | Une voix d'une personne sans mandat ouvert dans l'organe, ou sur une décision close, est refusée ; une voix en double n'a qu'un effet | `unit` |
| S4 | Un organe qui durcit le plafond de l'entité est accepté ; un organe qui l'affaiblit est refusé, et le plafond effectif est le plus strict de la chaîne ; un mutant déclaré qui laisserait passer l'affaiblissement est tué | `unit`, `mutants` |
| S5 | Chaque nouveau type de commande et de fait a son schéma fermé, ses exemples et contre-exemples, sans texte libre ; le contrat de l'OS d'associé est inchangé | `contrat` |
| S6 | Chaque règle nommée du § 10ter a sa ligne dans `docs/pilotage/a-confirmer.md` ; aucune n'a de test qui l'applique ; une décision dont aucune majorité légale n'est calculée se clôt sur le résultat constaté | `a-confirmer` ; `unit` (scénario @edge) |
| S7 | L'identifiant d'une entité est inchangé après un fait de changement de forme fictif, et l'ancienne forme se relit | `unit` `[hypothèse à valider : selon Q8]` |
| S8 | Aucun nom, aucune donnée personnelle réelle, aucun secret dans le dépôt, les faits et les journaux | `plancher` (secrets) ; `terrain` (journaux propres), si l'OS est livré en grappe |

Test de vérité (§ 5bis) : les deux associés rejouent S1 sur une entité fictive, chacun sur sa
machine.

## 18. Estimation budgétaire préliminaire (point 0)

- **Échelle visée** : Scrum, deux personnes.
- **Coût superviseur** : `[hypothèse à valider]` 2 à 4 jours de relecture et d'arbitrage, plus le
  temps du juriste, hors de cette estimation.
- **Coût modèle** : `[hypothèse à valider]` 6 à 10 stories, de l'ordre de 25 à 45 cycles ; fourchette
  large, resserrée par le pilotage.
- **Seed** : la tranche (27 stories, ≈ 26 j, ≈ 115 cycles au chiffrage du 2026-12-11) à stack égale ;
  l'OS d'entité réutilise noyau, contrat, audit, jetons et harnais, sans terrain neuf.
- **Target de challenge** : `[hypothèse à valider]` à fixer par le PO.

> Estimation = prior incertain, resserré story après story.

## 19. Questions ouvertes pour le PO

Questions de **modalité** ; la destination (ASBL, OS d'entité) est celle du PO. Option recommandée
en premier.

| # | Question | Option recommandée | Alternative |
|---|---|---|---|
| Q1 | Quelle porte accueille l'OS d'entité ? | **Clore la tranche (tag), puis ouvrir la porte `release`** : une seule porte de construction à la fois, la tranche reste une base taguée | une nouvelle épopée dans la porte `nouveau`, sans tag de clôture préalable |
| Q2 | La contradiction avec la RFC (OS d'entité après le cadrage réglementaire ; rien d'adopté avant le juriste) est-elle levée ? | **Oui, pour la structure seule** : l'OS porte entité, organes, membres, mandats, décisions ; toute règle de droit est nommée et non codée (§ 10ter) ; la RFC reste la règle pour le droit | **Juriste d'abord** : rien n'est construit avant la validation du glossaire belge |
| Q3 | Le « conseil » de la RFC reste-t-il un OS séparé dans une ASBL ? | **Non : un seul OS d'entité**, où l'assemblée générale et l'organe d'administration sont des organes (agrégats) de l'entité ; le « conseil » est lu comme l'organe d'administration (sobriété, RFC « deux ou trois OS au début ») | deux OS, entité et organe d'administration, comme la RFC le prévoit pour la coopérative et le conseil (synthèse, l. 73) |
| Q4 | Quelle place pour l'« organe désigné » qui tranche le silence ? | **Enregistrer seulement la désignation** : l'entité porte la référence de l'organe désigné, sans aucune règle de silence ; dans cette release, le silence ne tranche rien | désigner l'organe d'administration par défaut et coder la règle du silence pour les points réversibles, comme le « conseil » de la RFC |
| Q5 | Qui clôt une décision d'organe ? | **Une personne mandatée nommée constate le résultat** (adoptée, rejetée, sans suite) ; l'OS trace, il ne calcule pas | l'OS exige l'accord explicite de tous les mandatés (règle de gouvernance, non légale, plus stricte), le reste étant « sans suite » |
| Q6 | Où vit le principe « une fille durcit, jamais n'affaiblit » dans une ASBL seule ? | **Entité parent, organes filles**, sur le plafond d'habilitation déjà présent dans le noyau (`Plafonds.entite`, ADR-012) | le reporter à l'arrivée d'une seconde entité (fédération), sans paramètre dans cette release |
| Q7 | Comment relier « associé » (OS livré) à « membre » et « administrateur » ? | **Garder « associé » comme rôle de l'OS livré** et introduire « membre » et « administrateur » comme qualités dans l'entité, un associé pouvant les tenir ; contrat livré inchangé | renommer « associé » en « membre » partout (rupture du contrat, point irréversible, ADR-013) |
| Q8 | L'identité stable à travers un changement de forme est-elle dans le MVP ? | **Oui, l'identité seulement** : identifiant opaque et forme en attribut versionné ; la transformation reste hors MVP | tout reporter, la forme étant une constante tant qu'aucun pivot n'est engagé |
| Q9 | Comment désigner les personnes (membres, mandatés) dans la chaîne ? | **Identifiant opaque (sujet du royaume), données fictives** ; aucune donnée réelle avant la réponse du juriste sur les traces et l'effacement | chiffrement par personne et effacement par destruction de clé dès maintenant (RFC), au prix d'une story de plus |
| Q10 | La décision du 2026-12-12 « établissement en France » est-elle formellement remplacée au registre, et les formes françaises sortent-elles du périmètre ? | **Oui** : seule la forme « Belgique / ASBL » est portée ; les autres restent des feuilles nommées de l'arbre (note § 4), sans code | garder la France comme seconde forme fictive pour prouver que la forme est un attribut |

## 20. Questions pour le juriste

À ne pas trancher par le PO seul ; renvoi aux points de la note (§ 5) :

1. Livre 9 du CSA : nom et compétences de l'assemblée générale, composition de l'organe
   d'administration (art. 9:5), quorum, majorités, convocation, vote électronique (note, point 9).
2. ASBL et SaaS : art. 182 CIR 92, AR n° 38, rémunération des associés pour des prestations réelles
   (note, point 9).
3. Pivot en société coopérative : majorité en AG, nombre minimal d'actionnaires, sort d'un logiciel
   à l'actif, acte notarié (note, point 10).
4. Frais restants : BCE, UBO, comptes annuels 2026 (note, point 11).
5. Résidence de chaque associé et siège de direction effective : pays d'imposition et
   d'affiliation sociale (note, point 12).
6. Traces d'activité des personnes dans l'audit chaîné et leur effacement (RFC, « À valider avec un
   juriste »).

