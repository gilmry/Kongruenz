---
livrable: prd
projet: Kongruenz, OS d'entité (l'entité et ses organes), au-dessus de l'OS d'associé
persona: 02-product-manager (BMAD, TOGAF phases B-C)
version: 0.1
date: 2026-12-20
redige_par: agent (rôle conception-bmad, persona 02-product-manager)
entree: docs/conception/os-entite/01-product-brief.md v0.2 (validé par le PO le 2026-12-20, § « Décisions du PO », Q1 à Q10)
archetype: celui de la tranche (stateful api-first) pressenti ; l'archétype est engagé par l'architecte, pas ici
porte: release (ouverte au tag de clôture de la tranche, Q1)
signature_humaine:
  nom: —
  role: PO
  date: —
statut: VALIDÉ par le PO le 2026-12-20, v0.2 (§ « Décisions du PO »)
---

# PRD : l'OS d'entité de Kongruenz (v0.1)

*Livrable du Product Manager · TOGAF phases B-C. Chaque exigence renvoie à une capacité du brief
(§ 7.n), à un critère de succès du brief (S1 à S8) et, quand il y en a une, à une décision du PO
(Q1 à Q10). Elle porte un critère d'acceptation vérifiable par un gate de `AGENTS.md`. Ce PRD
n'invente rien que le brief n'a pas posé ; ce qu'il précise sans que le brief le tranche est marqué
`[hypothèse à valider]` ou renvoyé à une question du § 15. Il ne choisit ni archétype, ni
architecture, ni découpage fin : c'est le travail de l'architecte et du Scrum Master, qui suivent.*

*Aucune règle de droit n'est codée dans cette release (Q2). Les numéros d'exigence ont un préfixe
propre (`FR-E`, `NFR-E`) : ils ne recouvrent aucune exigence du PRD de la tranche
(`docs/conception/02-prd.md`, FR-001 à FR-034), qu'ils ne contredisent pas.*

## Décisions du PO (2026-12-20)

Les options recommandées sont retenues :

- **QP1** : constitution par consentement de tous les fondateurs cités ; l'entité n'existe qu'au dernier consentement ; aucun nombre minimal codé.
- **QP2** : admission, retrait, ouverture et clôture de mandat, durcissement de plafond citent chacun une décision d'organe adoptée et close ; l'OS ne vérifie pas la compétence de l'organe.
- **QP3** : votent à l'assemblée générale les membres dont la qualité est ouverte, sans mandat séparé.
- **QP4** : une décision adoptée réécrit la forme dans une nouvelle version (toujours « Belgique / ASBL »).
- **QP5** : la première voix est définitive.
- **QP6** : le module est lié au binaire et livré dans la grappe (arbitrage V5 posé par l'Architecte) ; flux de l'entité et journaux propres rejoués contre l'OS livré.

## 1. Résumé exécutif

La tranche a livré l'OS d'associé : un associé propose, consent, objecte, signale un conflit, et la
personne qui tranche une escalade est nommée, chaque fait étant signé, chaîné dans l'audit et
publié dans une vue en lecture seule. Cette release ajoute **un seul OS d'entité** (Q3) qui porte
**la structure seule** d'une ASBL de droit belge fictive (Q10) : l'entité et son identité stable
(Q8), ses deux organes (l'assemblée générale et l'organe d'administration, qui est le « conseil »
de la RFC), ses membres et ses mandats, et le cycle d'une décision d'organe (proposée, voix des
mandatés humains, résultat constaté par une personne mandatée nommée, close ; Q5). L'OS
**enregistre et trace** ; il ne calcule aucune validité. Le principe « une fille durcit, jamais
n'affaiblit » devient exécutable sur le plafond d'habilitation déjà présent (Q6). Les personnes
sont des identifiants opaques sur des données fictives (Q9). Le contrat 0.4.0 ne casse pas : on
ajoute, on ne change rien.

## 2. Objectifs produit (mesurables)

| # | Objectif | Mesure | Critère du brief | Gate |
|---|---|---|---|---|
| OE1 | Une décision d'organe se rejoue | le cycle complet laisse ses entrées dans l'audit chaîné, le rejeu est intact, une retouche est détectée | S1 | `unit`, `doc-vivante` |
| OE2 | Aucun agent ne décide | 0 proposition, voix ou constat accepté d'un jeton d'agent ou de service, même avec la portée | S2 | `unit`, `mutants` |
| OE3 | Seuls les mandatés votent, une fois | 0 voix acceptée sans mandat ouvert, sur décision close, ou en second effet | S3 | `unit` |
| OE4 | Une fille ne peut pas affaiblir | 0 plafond d'organe plus lâche que celui de l'entité accepté ; plafond effectif le plus strict de la chaîne | S4 | `unit`, `mutants` |
| OE5 | Le contrat s'étend sans rompre | chaque nouveau type a son schéma fermé, ses exemples et contre-exemples ; 0 changement d'un type, champ ou code du contrat 0.4.0 | S5 | `contrat` |
| OE6 | Aucune règle de droit n'est codée | chaque règle nommée a sa ligne à l'inventaire ; les scénarios de bord passent sans qu'aucun minimum, quorum ou majorité légale soit appliqué | S6 | `a-confirmer`, `unit` |
| OE7 | L'entité garde son identité | l'identifiant est inchangé quand la forme est réécrite, l'ancienne forme se relit | S7 | `unit` |
| OE8 | Pas de fuite | 0 secret, 0 nom, 0 donnée personnelle réelle dans le dépôt, les faits et les journaux | S8 | `plancher`, `terrain` |

Test de vérité (brief § 5bis) : les deux associés rejouent OE1 sur une entité fictive, chacun sur sa
machine. Ce n'est pas un gate ; c'est la preuve d'usage demandée par le brief.

## 3. Périmètre : release et hors release

**Dans la release** : brief § 11, points 1 à 7, dans les limites des décisions Q1 à Q10 : entité
« Belgique / ASBL » fictive, deux organes, qualités de membre, mandats, décision d'organe, plafond
d'entité et d'organe, liste des règles nommées, types du contrat et vue en lecture seule.

**Hors release** : voir § 12 (la liste du brief § 11, « Exclu », reprise et complétée).

## 4. Glossaire DDD

Le glossaire du brief (§ 8.1 et § 8.2) est repris **sans être figé** : ses termes juridiques gardent
le statut de la note de veille, aucun ne fait loi dans le code. Précisions opérationnelles, toutes
non juridiques :

- **Personne** : un identifiant opaque, le sujet d'un jeton du royaume (Q9) ; jamais un nom. La
  nature d'acteur `Personne`, `Agent` ou `Service` vient de l'habilitation (ADR-012, point 4).
- **Fondateur** : une personne citée dans l'acte qui constitue l'entité.
- **Qualité de membre** : lien daté (ouverture, clôture éventuelle) entre une personne et l'entité.
- **Mandat** : lien daté entre une personne et **un organe** de l'entité, qui lui donne voix dans
  cet organe. Un mandat ne dépend d'aucune qualité de membre, sauf ce que tranche QP3 pour
  l'assemblée générale.
- **Décision d'organe** : une proposition soumise à un organe ; ses états sont `proposee`, puis
  `close` après le constat. Son objet est de forme fermée (référence à un objet de l'entité, ou
  empreinte d'un document hors du bus), jamais un texte.
- **Voix** : `pour`, `contre` ou `abstention`, d'une personne mandatée dans l'organe, sur une
  décision `proposee`. `[hypothèse à valider : ces trois valeurs sont une liste de gouvernance, pas
  une règle de droit]`
- **Résultat constaté** : `adoptee`, `rejetee` ou `sans_suite`, déclaré par une personne mandatée
  nommée dans l'organe ; l'OS le trace à côté des voix et ne les compare pas (Q5).
- **Organe désigné** : la référence, portée par l'entité, de l'organe qui tranchera le silence ;
  dans cette release, il ne tranche rien (Q4).
- **Plafond** : le niveau d'habilitation du noyau (`Plafonds`, ADR-012, point 3). « Plus strict »
  s'entend dans l'ordre que le noyau applique déjà ; le plafond effectif d'une commande de l'entité
  est le plus strict entre celui du rôle, de l'entité et de l'organe.
- **Règle nommée** : une règle de droit identifiée, sourcée et versionnée, sans effet sur le code
  (brief § 10ter).

## 5. Bounded contexts → modules

| Contexte | Rôle dans la release | Où |
|---|---|---|
| Noyau (existant) | enveloppe, bus, audit chaîné signé, habilitations, plafond le plus strict ; inchangé dans son comportement | `crates/kongruenz-kernel` et adaptateurs |
| Rôle d'associé (existant) | inchangé ; ses types, ses codes et sa vue ne bougent pas (Q7) | `modules/associe` |
| Déploiement consenti (existant) | inchangé | `modules/deploiement` |
| Entité (nouveau, un seul OS, Q3) | entité, forme, organes, qualités de membre, mandats, décisions d'organe, plafonds de l'entité et de ses organes | `modules/entite` `[hypothèse à valider : nom et découpage en crates, architecte]` |

La liste des règles nommées n'est pas un contexte : c'est une donnée versionnée du dépôt, sans
moteur (brief § 9). L'entrée du nouveau module dans le binaire de tranche borné (règle V5 du gate
`verify`) est un arbitrage du PO que l'architecte posera (brief § 14 ; QP6).

## 6. Exigences fonctionnelles

Chaque exigence porte ses quatre classes de tests (`@happy`, `@negative`, `@edge`, `@security`) et
le gate qui les rejoue. Toute commande de l'entité suit la boucle de la tranche : commande → droits
(habilitation relue par identifiant de jeton) → fait signé → audit chaîné → vue. Toute commande
d'acte (constituer, consentir, admettre, retirer, ouvrir, clore, proposer, voter, constater, durcir)
exige la nature `Personne` ; seule la lecture est ouverte à d'autres natures, en lecture seule.

### Module : Entité

#### FR-E01 : Constituer une entité
- **En tant que** associé fondateur, **je veux** constituer une entité fictive de forme « Belgique /
  ASBL » avec ses fondateurs, **afin qu'**une personne morale existe dans Kongruenz et que chaque
  fait de sa structure s'y rattache.
- **Critères (Gherkin)** :
  - `Étant donné une personne qui propose la constitution d'une entité de forme Belgique / ASBL en citant des fondateurs, quand chaque fondateur cité a consenti, alors un fait « entité constituée » porte un identifiant opaque neuf, la forme et sa version, les fondateurs (identifiants opaques), et ouvre une qualité de membre par fondateur ; il laisse une entrée d'audit chaînée et signée.` (modalité du consentement : QP1)
  - `Étant donné une constitution dont un fondateur cité n'a pas consenti, alors aucune entité n'existe.`
- **Classes de tests** :
  - `@happy` : deux fondateurs, deux consentements, une entité, deux qualités de membre, la chaîne vérifiée.
  - `@negative` : forme hors liste (toute autre que Belgique / ASBL, Q10), fondateur hors forme, constitution rejouée sur une entité existante.
  - `@edge` : **un seul fondateur cité est accepté** (la règle asbl-deux-membres n'est pas codée, § 11) ; même message rejoué N fois, un seul effet ; deux constitutions concurrentes, deux entités distinctes.
  - `@security` : un jeton d'agent ne constitue ni ne consent, même avec la portée ; une personne non citée ne consent pas à la place d'un fondateur ; aucun nom ni texte libre dans la charge.
- **Gate** : `unit` (domaine et cas d'usage), `contrat` (schémas), `mutants` (nature `Personne`).
- **Capacité du brief** : § 7.2 ; décisions Q8, Q9, Q10.

#### FR-E02 : Forme juridique versionnée, identité stable
- **En tant que** associé, **je veux** que la forme de l'entité soit un attribut versionné et que
  son identifiant ne change jamais **afin que** l'entité survive plus tard à une transformation sans
  perdre son histoire.
- **Critères** :
  - `L'identifiant de l'entité est opaque et ne dérive ni de sa forme, ni de ses fondateurs, ni de sa date.`
  - `Étant donné une entité dont la forme est réécrite par un nouveau fait, quand on la relit, alors son identifiant est inchangé, la forme courante est la nouvelle et l'ancienne se relit avec sa version.` (le chemin qui écrit ce fait : QP4)
- **Classes de tests** :
  - `@happy` : forme courante relue avec sa version.
  - `@negative` : un fait qui changerait l'identifiant est refusé.
  - `@edge` : deux versions successives de la forme, la première reste lisible dans la vue et dans la chaîne.
  - `@security` : la réécriture de forme exige la nature `Personne` ; aucune transformation de droit (règle asbl-transformation-sc) n'est appliquée.
- **Gate** : `unit`.
- **Capacité du brief** : § 5, point 1 ; invariant 6 ; S7 ; Q8.

#### FR-E03 : Organes de l'entité et organe désigné
- **En tant que** associé, **je veux** que l'entité porte ses deux organes, l'assemblée générale et
  l'organe d'administration, et la référence de l'organe désigné **afin que** chaque décision et
  chaque mandat se rattachent à un organe nommé.
- **Critères** :
  - `Étant donné une entité constituée, alors elle porte exactement deux organes typés, assemblee_generale et organe_administration, chacun avec un identifiant opaque.`
  - `L'entité porte la référence d'un organe désigné parmi ses organes ; aucune commande ne la fait trancher quoi que ce soit dans cette release.` `[hypothèse à valider : l'organe désigné est fixé à la constitution]`
- **Classes de tests** :
  - `@happy` : les deux organes et l'organe désigné se relisent.
  - `@negative` : un troisième type d'organe est refusé par le schéma ; un organe désigné qui n'appartient pas à l'entité est refusé.
  - `@edge` : une décision restée sans voix n'est tranchée par personne, pas même par l'organe désigné (FR-E13).
  - `@security` : aucun abonné ne transforme le silence en décision (test qui l'affirme, comme FR-013 de la tranche).
- **Gate** : `unit`.
- **Capacité du brief** : § 7.2, § 11 point 2 ; Q3, Q4.

#### FR-E04 : Admettre un membre
- **En tant que** administrateur, **je veux** admettre une personne comme membre **afin que** la
  composition de l'entité soit tracée, datée et prouvée.
- **Critères** :
  - `Étant donné une décision d'organe close au résultat constaté adoptee et dont l'objet est l'admission de cette personne, quand l'admission est enregistrée, alors un fait « membre admis » ouvre une qualité de membre datée qui cite la décision.` (QP2)
  - `L'OS ne vérifie pas quel organe est compétent pour admettre : la règle relève du livre 9 du CSA, non lu, et n'est pas codée.`
- **Classes de tests** :
  - `@happy` : admission citant une décision adoptée, qualité ouverte, chaîne vérifiée.
  - `@negative` : décision inconnue, non close, rejetée, sans suite, ou d'un autre objet ; personne déjà membre.
  - `@edge` : admission rejouée, un seul effet ; une personne retirée puis réadmise a deux qualités datées distinctes.
  - `@security` : jeton d'agent refusé ; une décision d'une autre entité ne peut pas être citée.
- **Gate** : `unit`, `mutants`.
- **Capacité du brief** : § 7.3 ; flux § 10bis.

#### FR-E05 : Retirer un membre
- **En tant que** administrateur, **je veux** clore la qualité d'un membre **afin que** sa sortie
  soit un fait daté, sans effacer son entrée.
- **Critères** :
  - `Étant donné un membre dont la qualité est ouverte, quand son retrait est enregistré selon la même modalité que l'admission (QP2), alors un fait « membre retiré » clôt la qualité à sa date ; la qualité passée reste lisible.`
  - `Le retrait ne clôt aucun mandat par lui-même et n'en exige pas la clôture préalable.` `[hypothèse à valider : lien membre et mandat non codé, QP3]`
- **Classes de tests** :
  - `@happy` : retrait enregistré, qualité close, historique relu.
  - `@negative` : personne non membre ; qualité déjà close.
  - `@edge` : **le retrait du dernier membre est accepté** (aucun minimum légal codé, § 11) ; retrait rejoué, un seul effet.
  - `@security` : jeton d'agent refusé ; une correction de retrait est un nouveau fait, jamais une modification.
- **Gate** : `unit`.
- **Capacité du brief** : § 7.3.

#### FR-E06 : Ouvrir un mandat
- **En tant que** administrateur, **je veux** ouvrir le mandat d'une personne dans un organe **afin
  qu'**on sache qui a voix dans cet organe, depuis quand.
- **Critères** :
  - `Étant donné une décision close au résultat constaté adoptee dont l'objet est ce mandat, quand l'ouverture est enregistrée, alors un fait « mandat ouvert » lie la personne à l'organe à une date et cite la décision.` (QP2)
  - `Les mandats initiaux de l'organe d'administration sont ouverts par la constitution, sans décision préalable.` `[hypothèse à valider : sans quoi aucune première décision ne peut être votée]`
- **Classes de tests** :
  - `@happy` : mandat ouvert dans l'organe d'administration, visible dans la vue.
  - `@negative` : organe inconnu ou d'une autre entité ; mandat déjà ouvert pour cette personne dans cet organe.
  - `@edge` : **un seul mandat dans l'organe d'administration est accepté** (règle asbl-deux-administrateurs non codée) ; ouverture rejouée, un seul effet ; aucune durée de mandat n'est imposée (non trouvée par la note).
  - `@security` : jeton d'agent refusé ; aucun montant ni rémunération n'existe dans la charge (règle asbl-mandat-gratuit non codée, aucun flux d'argent).
- **Gate** : `unit`, `mutants`.
- **Capacité du brief** : § 7.3 ; invariant 2.

#### FR-E07 : Clore un mandat
- **En tant que** administrateur, **je veux** clore un mandat **afin que** la personne perde sa voix
  dans l'organe à une date tracée.
- **Critères** :
  - `Étant donné un mandat ouvert, quand sa clôture est enregistrée (QP2), alors un fait « mandat clos » le clôt à sa date ; une voix exprimée après cette date est refusée (FR-E11).`
- **Classes de tests** :
  - `@happy` : mandat clos, historique relu.
  - `@negative` : mandat inconnu ou déjà clos.
  - `@edge` : clôture du dernier mandat de l'organe acceptée, l'organe n'a plus de votant ; une décision en cours y reste `proposee`, visible comme telle, car seule une personne mandatée dans l'organe constate (FR-E12).
  - `@security` : jeton d'agent refusé ; une clôture ne réécrit pas les voix déjà exprimées.
- **Gate** : `unit`.
- **Capacité du brief** : § 7.3.

### Module : Décision d'organe

#### FR-E10 : Proposer une décision d'organe
- **En tant que** personne mandatée dans un organe, **je veux** soumettre une proposition à cet
  organe **afin que** ses mandatés puissent voter.
- **Critères** :
  - `Étant donné une personne qui détient un mandat ouvert dans l'organe, quand elle propose, alors un fait « décision proposée » porte l'organe, l'objet de forme fermée (type d'objet dans une liste fermée et référence, ou empreinte d'un document hors du bus) et l'état proposee.`
  - `La liste fermée des objets couvre au moins : admettre ou retirer un membre, ouvrir ou clore un mandat, réécrire la forme, durcir un plafond, et un objet générique par référence.` `[hypothèse à valider : liste à fixer par l'architecte]`
- **Classes de tests** :
  - `@happy` : proposition acceptée, auditée, visible en `proposee`.
  - `@negative` : personne sans mandat dans l'organe ; objet hors liste ; référence hors forme.
  - `@edge` : deux propositions de même objet coexistent, chacune son identifiant ; proposition rejouée, un seul effet.
  - `@security` : un jeton d'agent peut préparer hors du bus mais ne propose pas (nature `Personne`) ; aucune instruction en langage naturel ne peut entrer, aucun champ de texte libre n'existe.
- **Gate** : `unit`, `contrat`, `mutants`.
- **Capacité du brief** : § 7.4 ; invariant 1.

#### FR-E11 : Exprimer une voix
- **En tant que** personne mandatée dans l'organe, **je veux** voter sur une décision proposée
  **afin que** ma voix soit tracée sous mon mandat.
- **Critères** :
  - `Étant donné une décision proposee et une personne dont le mandat dans cet organe est ouvert à la date de la voix, quand elle vote pour, contre ou abstention, alors un fait « voix exprimée » porte la décision, la valeur et le mandat sous lequel elle vote.`
  - `Une personne exprime au plus une voix par décision ; le même message rejoué n'a pas de second effet ; une seconde voix différente suit QP5.`
- **Classes de tests** :
  - `@happy` : deux mandatés votent, deux voix tracées.
  - `@negative` : personne sans mandat, mandat clos avant la date de la voix, mandat dans un autre organe, décision inconnue ou close, valeur hors liste.
  - `@edge` : la même voix rejouée 100 fois en concurrence, un seul effet ; voix à la date exacte de clôture du mandat.
  - `@security` : jeton d'agent refusé même avec la portée ; un mutant déclaré qui lèverait le contrôle du mandat est tué.
- **Gate** : `unit`, `mutants`.
- **Capacité du brief** : § 7.4 ; invariants 1 à 3 ; S2, S3.

#### FR-E12 : Constater le résultat et clore
- **En tant que** personne mandatée dans l'organe, **je veux** constater le résultat d'une décision
  **afin qu'**elle soit close sous mon nom, sans que l'OS calcule à ma place.
- **Critères** :
  - `Étant donné une décision proposee, quand une personne mandatée dans l'organe constate adoptee, rejetee ou sans_suite, alors un fait « résultat constaté » porte le résultat et l'identité de la personne qui constate (acteur de l'enveloppe), et la décision passe close.`
  - `Une décision close n'accepte plus ni voix ni second constat ; une correction est une nouvelle décision qui cite la première.`
  - `Le résultat constaté est tracé à côté des voix ; l'OS ne les compare pas et ne le refuse pas au motif d'un décompte.` (Q5 ; FR-E13)
- **Classes de tests** :
  - `@happy` : deux voix pour, constat adoptee, décision close, chaîne vérifiée (S1).
  - `@negative` : constat d'une personne sans mandat dans l'organe ; résultat hors liste ; second constat sur une décision close.
  - `@edge` : constat sans aucune voix exprimée ; deux constats concurrents, un seul gagne (conflit de version).
  - `@security` : jeton d'agent refusé ; un mutant déclaré qui laisserait une voix entrer après la clôture est tué.
- **Gate** : `unit`, `mutants`, `doc-vivante`.
- **Capacité du brief** : § 7.4 ; invariant 4 ; Q5.

#### FR-E13 : Aucune validité calculée, le silence ne tranche rien
- **En tant que** juriste lecteur, **je veux** voir que l'OS n'applique ni quorum, ni majorité, ni
  règle du silence **afin de** savoir qu'aucune règle non validée n'agit.
- **Critères** :
  - `Étant donné une voix pour et une voix contre (partage à deux), quand un mandaté constate sans_suite, adoptee ou rejetee, alors la décision se clôt sur le résultat constaté.`
  - `Étant donné une décision proposee sans voix ni constat, quel que soit le temps écoulé, alors elle reste proposee : aucun délai, aucun organe désigné ne la tranche.`
- **Classes de tests** :
  - `@happy` : partage un contre un clos `sans_suite`.
  - `@negative` : aucune commande ni abonné ne produit de résultat sans constat humain.
  - `@edge` : constat `adoptee` avec une seule voix pour sur deux mandatés, accepté (règles asbl-quorum et asbl-majorites non codées).
  - `@security` : aucun fait de résultat n'est émis par une nature `Agent` ou `Service`.
- **Gate** : `unit` (scénarios `@edge` de S6), `doc-vivante`.
- **Capacité du brief** : § 7.4 ; S6 ; Q4, Q5 ; risque R6.

### Module : Plafonds (durcir sans affaiblir)

#### FR-E20 : Plafond porté par l'entité
- **En tant que** associé, **je veux** que l'entité porte son plafond d'habilitation **afin que** le
  plafond de l'entité du noyau (ADR-012, point 3) ait enfin un porteur, pour les commandes de l'OS
  d'entité.
- **Critères** :
  - `Étant donné une entité constituée avec un plafond, quand une commande de cette entité est traitée, alors le plafond effectif est le plus strict entre celui du rôle, celui de l'entité et celui de l'organe concerné.`
  - `Les plafonds de l'OS d'associé et du déploiement consenti ne changent pas dans cette release.` `[hypothèse à valider : la constante Niveau(3) de modules/associe reste en place, Q7]`
- **Classes de tests** :
  - `@happy` : commande d'un niveau suffisant acceptée sous le plafond de l'entité.
  - `@negative` : commande d'un niveau insuffisant pour le plafond effectif refusée, par le code de refus existant.
  - `@edge` : plafond de l'entité égal à celui du rôle.
  - `@security` : le plafond ne voyage pas dans l'enveloppe, il est relu (ADR-012, point 2).
- **Gate** : `unit`.
- **Capacité du brief** : § 7.5 ; Q6.

#### FR-E21 : Durcir le plafond d'un organe, jamais l'affaiblir
- **En tant que** personne mandatée dans un organe, **je veux** fixer pour cet organe un plafond
  plus strict que celui de l'entité **afin qu'**une fille puisse durcir la règle de son parent, et
  jamais l'affaiblir.
- **Critères** :
  - `Étant donné une décision adoptee dont l'objet est le plafond de l'organe (QP2), quand le plafond demandé est plus strict ou égal à celui de l'entité, alors un fait « plafond durci » est enregistré ; quand il est plus lâche, la commande est refusée par une erreur typée et rien n'est écrit.`
- **Classes de tests** :
  - `@happy` : organe durci, plafond effectif = le plus strict de la chaîne.
  - `@negative` : plafond plus lâche que celui de l'entité, refusé.
  - `@edge` : plafond égal accepté ; durcissement puis tentative de retour au plafond de l'entité, refusée comme un affaiblissement `[hypothèse à valider : un retour arrière passe-t-il par l'entité ?]`.
  - `@security` : un mutant déclaré qui laisserait passer l'affaiblissement est tué ; jeton d'agent refusé.
- **Gate** : `unit`, `mutants`.
- **Capacité du brief** : § 7.5 ; invariant 5 ; S4 ; Q6.

### Module : Vue et preuve

#### FR-E30 : Lire l'entité en lecture seule
- **En tant que** associé ou cockpit, **je veux** lire l'entité, sa forme et ses versions, ses
  organes, ses qualités de membre, ses mandats et ses décisions avec leurs voix et leur constat
  **afin de** voir la structure sans pouvoir la modifier.
- **Critères** :
  - `La vue n'expose que des valeurs de forme fermée : identifiants opaques, types, dates, états, versions, résultat de la dernière vérification de la chaîne ; ni nom, ni identifiant de jeton, ni charge brute.`
  - `La vue de l'entité est reconstruite à l'identique au redémarrage du binaire sur la même base.`
  - `La vue de l'associé (GET /v1/faits) ignore les faits de l'entité, comme elle ignore ceux du déploiement (attente-l3b, L3b-2) ; le sens de PageFaits.chaine ne change pas.`
- **Classes de tests** :
  - `@happy` : une entité constituée apparaît, avec ses deux organes et ses membres.
  - `@negative` : une écriture sur la vue est refusée ; une entité inconnue rend le code de refus existant.
  - `@edge` : entité sans décision ; chaîne rompue affichée comme telle.
  - `@security` : aucune donnée personnelle dans la projection ; une nature `Agent` lit sans pouvoir agir ; la vue n'a aucun accès au bus de commandes.
- **Gate** : `unit`, `contrat`, `services` (reconstruction sur PostgreSQL).
- **Capacité du brief** : § 7.1 ; § 11 point 7.

#### FR-E31 : Vérifier la chaîne de l'entité par rejeu
- **En tant que** associé, **je veux** rejouer la chaîne d'audit de l'entité **afin de** savoir si
  son histoire a été touchée.
- **Critères** :
  - `Étant donné les faits d'une entité, quand on vérifie son flux par la route de vérification existante, alors le résultat est intact avec le nombre d'entrées ; après la retouche d'un champ couvert en base, il est rompu avec la version et la raison.`
- **Classes de tests** :
  - `@happy` : constitution, admission, décision complète : chaîne intacte.
  - `@negative` : chaque champ couvert retouché, une entrée supprimée ou insérée, détectés.
  - `@edge` : flux d'une entité sans autre fait que sa constitution.
  - `@security` : une entrée re-signée par une clé inconnue est détectée.
- **Gate** : `unit`, `services`.
- **Capacité du brief** : invariant 7 ; S1.

### Module : Règles nommées

#### FR-E40 : Liste des règles nommées, sans effet sur le code
- **En tant que** juriste lecteur ou agent de veille, **je veux** une liste des règles de droit
  nommées, chacune avec un identifiant stable, sa source, son statut et sa version **afin de**
  savoir ce que l'OS appliquera un jour, et que rien n'en est appliqué aujourd'hui.
- **Critères** :
  - `Les quinze règles du brief § 10ter vivent dans le dépôt avec leur identifiant, leur source, leur statut et la version 1.` `[hypothèse à valider : emplacement, un fichier du domaine plutôt que le brief, architecte]`
  - `Chaque règle a sa ligne dans docs/pilotage/a-confirmer.md, et le gate a-confirmer est vert.`
  - `Aucun test n'applique une règle nommée ; les scénarios @edge de FR-E01, E05, E06 et E13 prouvent qu'aucun minimum, quorum ni majorité n'est appliqué.`
  - `Un agent de veille n'a aucun droit d'action : il peut proposer une issue sur un identifiant de règle, jamais une nouvelle version.`
- **Classes de tests** :
  - `@happy` : la liste se lit, chaque identifiant est unique.
  - `@negative` : une règle sans ligne à l'inventaire rougit le gate `a-confirmer`.
  - `@edge` : une nouvelle version de règle garde l'ancienne lisible (procédure écrite, pas de moteur).
  - `@security` : aucune commande de l'OS ne lit cette liste ; un jeton d'agent de veille n'a aucune portée d'écriture.
- **Gate** : `a-confirmer`, `unit` (scénarios de bord cités).
- **Capacité du brief** : § 7.6 ; § 10ter ; S6 ; Q2.

## 7. Exigences non fonctionnelles

| # | Domaine | Exigence | Critère d'acceptation | Gate |
|---|---|---|---|---|
| NFR-E01 | Sécurité, nature d'acteur | toute commande d'acte de l'entité exige la nature `Personne`, vérifiée dans le domaine ; un agent ne constitue, ne consent, ne propose, ne vote, ne constate ni ne durcit | pour chaque type de commande, un test refuse un jeton d'agent et de service porteurs de la portée ; un mutant déclaré par contrôle, tué | `unit`, `mutants` |
| NFR-E02 | Sécurité, jetons | jetons courts, seul l'identifiant voyage, révocation honorée, comme la tranche (FR-006) | jeton expiré, hors portée, de niveau insuffisant, révoqué ou d'un autre royaume : refus typé, journalisé sans le jeton | `unit`, `services` |
| NFR-E03 | Audit chaîné et signé | chaque fait de l'entité laisse une entrée chaînée et signée ; aucune écriture sans signature ; signataire indisponible = rien d'écrit | rejeu intact sur le parcours complet ; signataire coupé : refus sans entrée partielle | `unit`, `services` |
| NFR-E04 | Idempotence | un message déjà traité ne produit ni nouvel effet ni nouvelle entrée d'audit (DoD 5 de la tranche) | chaque commande de l'entité rejouée 100 fois en concurrence : un fait, une entrée | `unit` |
| NFR-E05 | Contrat 0.4.0 : aucune rupture | les types de l'entité s'ajoutent (version 0.5.0 du contrat, ajout seul) ; aucun type, champ, valeur, code ou route du contrat 0.4.0 ne change ni ne disparaît | les exemples et contre-exemples existants passent inchangés ; un test compare les schémas 0.4.0 aux nouveaux et échoue sur tout retrait ou changement | `contrat` |
| NFR-E06 | Charges fermées | chaque nouveau type a un schéma fermé (`additionalProperties: false`), ses exemples et contre-exemples ; aucun champ de texte libre | gate `contrat` vert ; contre-exemple par champ en trop, énumération hors liste, chaîne hors forme | `contrat` |
| NFR-E07 | Données fictives | personnes en identifiants opaques, entité fictive ; aucun nom, aucune donnée réelle (membres, mandats, statuts) dans le dépôt, les exemples, les faits | aucun nom de personne dans les exemples et les tests ; gate secrets vert | `plancher` |
| NFR-E08 | Journaux propres | ni secret, ni jeton, ni donnée personnelle fictive semée, ni charge en écho dans les journaux et les métriques du parcours de l'entité | si l'OS est livré en grappe (QP6), le contrôle de la story 4.7 couvre le parcours de l'entité et ne trouve rien | `terrain` (`harness/journaux-propres.sh`) |
| NFR-E09 | Aucune règle de droit codée | aucune règle du § 10ter n'est appliquée par le code | scénarios `@edge` de FR-E13 et FR-E40 verts ; revue du validateur | `unit`, `a-confirmer` |
| NFR-E10 | Pureté et dépendances | le domaine de l'entité sans infrastructure (ADR-002) ; aucune dépendance hors `ADR-016-dependances-par-lot.md` sans arbitrage | gate `verify` (pureté, binaire borné) et `plancher` (`cargo deny`) verts | `verify`, `plancher` |
| NFR-E11 | Non-régression | l'OS d'associé et le déploiement consenti se comportent comme à la clôture de la tranche | tous les tests, scénarios de doc vivante et mutants existants restent verts | `unit`, `doc-vivante`, `mutants` |
| NFR-E12 | Migrations | toute table ajoutée a sa migration réversible | montée, descente, montée sur PostgreSQL jetable, schéma identique | `plancher` |
| NFR-E13 | Sobriété | une commande de l'entité donne son fait audité dans l'ordre de grandeur de la tranche (p95 de 1,4 à 1,8 ms mesuré en grappe) | mesure, pas gate, au rejeu de la livraison | — |

## 8. Frontend UX

Hors scope (archétype de la tranche ; la vue est lue par le cockpit, produit Foyer). Les parcours
par persona du brief (§ 6) sont portés par les flux du § 9.

## 9bis. Contrat API (pressenti)

Le contrat est écrit avant le code par l'architecte (`docs/contrat/openapi.yaml`, ADR-013). Ce PRD
n'en fixe que l'enveloppe :

| Méthode | Chemin | Rôle | FR |
|---|---|---|---|
| POST | `/v1/commandes` (existante) | nouveaux types de commandes de l'entité, à charge fermée, aiguillés sur leur type comme ceux du déploiement | FR-E01 à E21 |
| GET | une ressource de lecture de l'entité, sur le modèle de `GET /v1/deploiements/{demande_id}` `[hypothèse à valider : forme, architecte]` | vue de l'entité en lecture seule | FR-E30 |
| GET | `/v1/audit/{flux_type}/{flux_id}/verification` (existante) | nouveau type de flux de l'entité, ajouté à l'énumération | FR-E31 |
| GET | `/v1/schemas/{type}/{version}` (existante) | schémas des nouveaux types | NFR-E06 |

Codes de refus : les codes existants servent partout où ils suffisent ; un code propre à l'entité ne
s'ajoute que s'il manque (par exemple, un affaiblissement de plafond ou une voix sans mandat), sans
écho de la charge, ajout seul (NFR-E05).

## 9. Documentation vivante

Flux critiques, chacun un scénario BDD lié à un test (gate `doc-vivante`) :

1. Constituer une entité à deux fondateurs → deux organes → deux qualités de membre → vue.
2. Décision complète : proposée → deux voix → résultat constaté → close → chaîne intacte (S1).
3. Jeton d'agent porteur de la portée : proposition, voix et constat refusés (S2).
4. Voix sans mandat, sur décision close, en double : refusée ou sans second effet (S3).
5. Un organe durcit, puis tente d'affaiblir : accepté, puis refusé (S4).
6. Partage un contre un, constaté `sans_suite` : close sans qu'aucune règle tranche (S6).
7. Retouche en base d'une entrée de l'entité → vérification rompue.

## 10. Modèle de données (entités DDD)

Entités pressenties (brief § 13) : Entité (avec sa forme versionnée et son plafond), Organe (avec
son plafond), QualitéDeMembre, Mandat, DécisionD'organe, Voix. Leur passage en tables PostgreSQL
(état reconstruit par repli des faits ou table d'état, ADR-008) est le travail de l'architecte ; les
faits restent dans `audit_entrees`, ajout seul, sans `UPDATE` ni `DELETE` pour le rôle applicatif.

## 11. Règles de droit exclues de la release

Toutes les règles du **brief § 10ter** sont nommées et **non codées** : asbl-deux-membres,
asbl-deux-administrateurs, asbl-sans-avantage-patrimonial, asbl-responsabilite-administrateurs,
asbl-mandat-gratuit, asbl-quorum, asbl-majorites, asbl-convocation, asbl-vote-electronique,
asbl-publication-moniteur, asbl-comptes-annuels, asbl-ubo, asbl-impot-saas,
asbl-transformation-sc, traces-et-effacement. Leur contenu, leur source et leur statut sont ceux du
brief, qui reprend la note de veille sans les relever ; ce PRD ne les recopie pas. Chacune attend un
juriste, puis un arbitrage du PO, puis une story à elle, sourcée et versionnée (brief § 12).

Conséquences sur les exigences : FR-E01, E05 et E06 acceptent un seul fondateur, un seul membre
restant ou un seul administrateur ; FR-E13 n'applique ni quorum ni majorité ; FR-E06 ne porte aucun
montant ; FR-E02 n'applique aucune transformation ; aucune exigence ne publie, ne dépose ni ne
déclare quoi que ce soit (Moniteur, greffe, BNB, UBO).

## 12. Hors release

- Toute règle de droit (§ 11) et le moteur de règles par juridiction, l'arbre de paquets.
- La transformation de forme (ASBL vers société coopérative) et la réserve indisponible ; seule
  l'identité stable est posée (Q8).
- Les formes françaises (SAS, SARL, SCOP, CAE) et les autres formes belges (SRL, SC) (Q10).
- La règle du silence ; seule la désignation de l'organe désigné est enregistrée (Q4).
- Un second OS pour l'organe d'administration (Q3).
- Le renommage d'« associé » et tout changement de l'OS d'associé, de ses types ou de sa vue ; le
  lien d'un acte de l'associé à l'entité au nom de laquelle il agit (Q7).
- Le chiffrement par personne, l'effacement par destruction de clé et toute donnée réelle (Q9).
- Les régimes de majorité et le dépouillement de `koprogo` ; le vote électronique ; la convocation.
- Les flux d'argent vers un membre, la comptabilité, la facturation du SaaS.
- Le vote entre entités et la fédération ; une seconde entité.
- Le rechiffrement des preuves vers un nouveau membre.
- L'interface du cockpit (produit Foyer) : une proposition lui sera adressée, comme pour la tranche.

## 13. Épopées de la release

Découpage au niveau épopée et story candidate ; le Scrum Master le rend exécutable (tailles, tours,
couches, ordre fin). Priorités MoSCoW proposées.

### Épopée E0 — Le module d'entité existe et est jugé · Must
| Story candidate | Valeur | Critère |
|---|---|---|
| E0.1 Squelette du module d'entité jugé par les gates | les stories suivantes bouclent dès le premier tour | `verify`, `lint`, `unit` verts sur le module vide ; entrée dans le binaire borné selon l'arbitrage du PO (QP6) |
| E0.2 Contrat 0.5.0 en ajout seul | les types de l'entité sont écrits avant le code et le contrat 0.4.0 est gardé | `contrat` vert ; test de non-rupture contre 0.4.0 (NFR-E05) |

### Épopée E1 — L'entité et ses organes · Must
| Story candidate | Valeur | Critère |
|---|---|---|
| E1.1 Constituer une entité fictive « Belgique / ASBL » (FR-E01) | une personne morale existe dans Kongruenz, consentie par ses fondateurs | `unit`, `mutants` ; un fondateur seul accepté (`@edge`) |
| E1.2 Organes et organe désigné (FR-E03) | chaque décision et chaque mandat ont un organe nommé | `unit` ; le silence ne tranche rien |
| E1.3 Forme versionnée, identité stable (FR-E02) | l'entité survivra à une transformation sans perdre son histoire | `unit` ; identifiant inchangé, ancienne forme relue (S7) |

### Épopée E2 — Membres et mandats · Must
| Story candidate | Valeur | Critère |
|---|---|---|
| E2.1 Admettre et retirer un membre (FR-E04, E05) | la composition de l'entité est tracée et datée | `unit`, `mutants` ; dernier membre retirable (`@edge`) |
| E2.2 Ouvrir et clore un mandat (FR-E06, E07) | on sait qui a voix dans quel organe, depuis quand | `unit`, `mutants` ; un administrateur seul accepté (`@edge`) |

### Épopée E3 — La décision d'organe · Must
| Story candidate | Valeur | Critère |
|---|---|---|
| E3.1 Proposer une décision (FR-E10) | une question est posée à un organe par un mandaté humain | `unit`, `contrat`, `mutants` |
| E3.2 Voter sous mandat (FR-E11) | chaque voix est prouvée sous son mandat, une seule par personne | `unit`, `mutants` (S2, S3) |
| E3.3 Constater et clore, sans calcul (FR-E12, E13) | la décision est close par un humain nommé ; aucune règle non validée n'agit | `unit`, `mutants`, `doc-vivante` (S1, S6) |

### Épopée E4 — Durcir sans affaiblir · Should
| Story candidate | Valeur | Critère |
|---|---|---|
| E4.1 Plafond de l'entité porté et plafond d'organe durci (FR-E20, E21) | le principe parent-fille de la RFC devient exécutable sans droit codé | `unit`, `mutants` ; affaiblissement refusé (S4) |

### Épopée E5 — Lire, prouver, livrer · Must
| Story candidate | Valeur | Critère |
|---|---|---|
| E5.1 Vue de l'entité, reconstruite au redémarrage (FR-E30) | les associés et le cockpit voient la structure sans pouvoir la modifier | `unit`, `contrat`, `services` |
| E5.2 Vérification de la chaîne de l'entité (FR-E31) | toute retouche de l'histoire de l'entité se voit | `unit`, `services` |
| E5.3 Flux critiques en doc vivante (§ 9) | les sept flux sont lisibles par un humain et rejoués | `doc-vivante` |
| E5.4 Livraison de l'entité et journaux propres (NFR-E08), selon QP6 | les associés rejouent la décision sur l'OS livré (test de vérité) | `terrain` ou livraison locale, `harness/journaux-propres.sh` |

### Épopée E6 — Règles nommées · Should
| Story candidate | Valeur | Critère |
|---|---|---|
| E6.1 Liste versionnée des règles nommées (FR-E40) | le juriste et l'agent de veille ont un identifiant stable où se rattacher | `a-confirmer` vert ; scénarios `@edge` cités verts |

Ordre proposé : E0, puis E1, E2, E3 ; E4 et E6 dès E1 ; E5 en fil continu, E5.4 en dernier. Le
brief estime 6 à 10 stories ; ce découpage en propose 14 candidates, que le Scrum Master peut
regrouper (`[hypothèse à valider : la fourchette du brief tient]`).

## 14. Risques

Les risques R1 à R10 du brief (§ 15) restent ouverts ; ceux qui touchent ce PRD :

| # | Risque | Probabilité | Impact | Mitigation |
|---|---|---|---|---|
| RP1 | **Une règle de droit entre sous couvert de structure** (minimum de membres, compétence d'un organe, majorité) | moyenne | moyen | scénarios `@edge` qui échoueraient si elle était codée (§ 11) ; revue du validateur ; brief R9 |
| RP2 | **Rupture du contrat** par une énumération ou un code modifié | faible | haut (point irréversible) | NFR-E05 : test de non-rupture contre 0.4.0 au gate `contrat` |
| RP3 | **Amorçage** : sans mandat initial, aucune première décision ne peut être votée ; sans décision, aucun mandat ne s'ouvre | certaine si rien n'est prévu | moyen | mandats initiaux ouverts par la constitution (FR-E06, hypothèse) ; QP1, QP2 |
| RP4 | **Composition identique des deux organes** à deux personnes : partage un contre un, décisions sans suite | haute | moyen | l'OS constate `sans_suite` sans trancher (FR-E13) ; brief R6 |
| RP5 | **Entrée du module dans le binaire borné** (V5) retardée par l'arbitrage | moyenne | moyen | arbitrage posé par l'architecte au début de la release (QP6) |
| RP6 | **Identifiants opaques reliables à des personnes** dans une chaîne immuable dès les données réelles | moyenne | haut à terme | données fictives seulement (NFR-E07) ; règle traces-et-effacement au juriste avant toute donnée réelle |
| RP7 | **Mémoire du poste** si l'entité est livrée en grappe (2,5 Go exigés avant la levée) | moyenne | faible | même binaire, même image ; aucun service neuf |

## 15. Questions ouvertes pour le PO

Questions de **modalité**, que le brief ne tranche pas ; option recommandée en premier.

| # | Question | Option recommandée | Alternative |
|---|---|---|---|
| QP1 | Comment l'entité est-elle constituée ? | **Une personne propose la constitution, chaque fondateur cité consent ; l'entité n'existe qu'au dernier consentement**, avec les qualités de membre des fondateurs, les mandats initiaux de l'organe d'administration et l'organe désigné (aucun nombre minimal de fondateurs n'est exigé) | un seul acte d'un associé constitue l'entité ; les autres personnes entrent ensuite par admission |
| QP2 | Comment sont enregistrés l'admission, le retrait d'un membre, l'ouverture et la clôture d'un mandat, et le durcissement d'un plafond ? | **Chacun cite une décision d'organe close au résultat constaté `adoptee`, de l'objet correspondant ; l'OS ne contrôle pas quel organe est compétent** (règle du livre 9, non codée) | un acte direct d'un administrateur, contresigné par un second, sans décision d'organe |
| QP3 | Qui vote à l'assemblée générale ? | **Les personnes dont la qualité de membre est ouverte, sans mandat séparé** ; les mandats ne servent qu'à l'organe d'administration | des mandats explicites dans les deux organes, ouverts comme ceux de l'organe d'administration, sans lien codé avec la qualité de membre |
| QP4 | Par quel chemin la forme est-elle réécrite, pour prouver l'identité stable (S7) ? | **Par une décision adoptée dont l'objet est la forme, la seule forme admise restant « Belgique / ASBL » dans une nouvelle version** ; aucune transformation vers une autre forme | aucune commande dans cette release : la stabilité se prouve seulement par un fait de test, la forme restant à sa première version |
| QP5 | Une personne peut-elle changer sa voix avant la clôture ? | **Non : la première voix est définitive** ; une seconde voix différente est refusée, le même message rejoué n'a pas de second effet | la dernière voix l'emporte tant que la décision n'est pas close, chaque voix restant tracée |
| QP6 | L'OS d'entité est-il lié au binaire et livré en grappe dans cette release ? | **Oui : lié au binaire de l'OS (règle V5 élargie au module d'entité, arbitrage que l'architecte posera), livré par la livraison locale, journaux propres et flux de l'entité rejoués contre l'OS livré** | prouvé hors grappe seulement (`unit`, `services`, `contrat`, `doc-vivante`), la livraison venant dans une release suivante |

## 16. Contraintes et hypothèses

- Le brief v0.2 fait autorité ; ses décisions Q1 à Q10 ne sont pas rouvertes ici.
- La RFC reste la règle pour le droit (Q2) : rien de juridique n'est adopté avant le juriste.
- Les termes juridiques gardent le statut de la note ; les marquages qui en relèvent sont tenus par
  le gate `a-confirmer` (`docs/pilotage/a-confirmer.md`).
- Stack, terrain et gates de la tranche, inchangés ; aucune dépendance hors ADR-016 sans arbitrage.
- Dépôt public : aucun nom de personne, nulle part.

## 17. Critères de succès de la release

OE1 à OE8, chacun prouvé par son gate rejoué par `bash harness/ci.sh` (avec `KZ_SERVICES=1` et,
si QP6 retient la livraison, `KONGRUENZ_TERRAIN=1`), puis le test de vérité des deux associés, puis
la gate review de la release.
