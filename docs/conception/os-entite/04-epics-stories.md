---
livrable: epics-stories
projet: Kongruenz, OS d'entité (l'entité et ses organes), au-dessus de l'OS d'associé
persona: 04-scrum-master (BMAD, TOGAF phase E)
version: 0.2
date: 2026-12-20
redige_par: agent (rôle conception-bmad, persona 04-scrum-master)
entree:
  - docs/conception/os-entite/01-product-brief.md v0.2 (validé par le PO le 2026-12-20, Q1 à Q10)
  - docs/conception/os-entite/02-prd.md v0.2 (validé par le PO le 2026-12-20, QP1 à QP6)
  - docs/conception/os-entite/03-architecture.md v0.2 (validée par le PO le 2026-12-20, QA-1 à QA-5 ; A-2, A-3, A-5)
  - docs/adr/ADR-022-os-entite-un-agregat-en-event-sourcing.md (accepté le 2026-12-20)
  - docs/conception/os-entite/05-validation.md v0.1 (PASS sous conditions : C-1 à C-7, F-1 à F-8 ; C-1 et C-2 tranchées par le PO le 2026-12-20)
archetype: stateful api-first (inchangé ; Frontend hors scope ; harnais de contrat déjà en place, étendu par E0.2)
porte: release « OS d'entité », phase A
signature_humaine:
  nom: —
  role: PO
  date: —
statut: VALIDÉ par le Validateur (revalidation v0.2 du 2026-12-20 : PASS, corrections mécaniques N-1 à N-8) ; attend le passage au pilotage
---

# Épopées et stories : l'OS d'entité de Kongruenz (v0.2)

*Livrable du Scrum Master · TOGAF phase E. Une épopée par capacité du PRD (§ 13) ; une story = un
tour du cercle (rouge, vert, bleu), « Agent IA Ready ». Ce document découpe l'architecture validée
sans rien y ajouter : chaque garde citée est un invariant I-n de l'architecture (§ 2.3), chaque
exigence de sécurité un `SEC-0xx` de son modèle de menaces (§ 13). Ce que les livrables validés ne
tranchent pas est renvoyé au § « Questions pour le PO ».*

## Corrections du Validateur (2026-12-20, mécaniques, sans décision)

Faites par le persona 05 au rapport `05-validation.md`, constats M-1 à M-7 : `M-ADR-013-6` renuméroté
`M-SEC-021-3` (plafond de cinq) ; NFR-E01 et NFR-E04 ajoutées à E1.2, NFR-E11 à E4.1 (alignement sur
la matrice) ; nombre d'exemples du contrat mis à jour ; exclusivité des charges étendue à celles de
0.4.0 (architecture § 9.2) ; bornes de QS-1 reportées dans E0.2 (tranchée par le PO le 2026-12-20) ;
phrase de l'estimation rectifiée (11 stories, une de plus que la fourchette du brief).

## Corrections du Validateur à la revalidation (2026-12-20, mécaniques, sans décision)

Faites par le persona 05 (`05-validation.md`, « Revalidation v0.2 », N-1 à N-8) : cas `entite-postgres`
ajouté à `harness/autotest-tranche.sh` en E0.1 (sinon `M-ADR-022-1` survit) ; fichier et sélection
de `M-SEC-019-1`, `M-SEC-020-1` et `M-SEC-021-1` nommés (forme autonome `Commande.1.json`) ;
`RACINES` de `contrat-schemas.py` et registre du test de contrat cités en E0.2 ; test SEC-010 de E3.2
aligné sur `M-SEC-010-3` ; R-14 jugée aussi à l'enregistrement, comme le dit la règle d'acte ;
jeton « autre royaume » de E5.2 remplacé par un jeton signé d'une clé étrangère (un seul royaume en
grappe) ; phrase sur les sélections rectifiée ; QS-2 marquée tranchée par le PO.

## Levée des conditions du Validateur (v0.2, 2026-12-20)

Rebouclage du Scrum Master sur `05-validation.md`. C-1 et C-2 tranchées par le PO le 2026-12-20
(option recommandée chacune) ; les autres, sans décision du PO. Chaque ligne renvoie à sa correction.

| # | Levée | Où |
|---|---|---|
| C-1 | **Décision du PO** : E0.1 élargit le motif `PROTEGE` de `harness/mutants.py` à `FR-E\d{2}` et `NFR-E\d{2}` ; autotest `harness/autotest-protege.sh` (identifiants du PRD admis, quatre identifiants faux rougis, code 4) ; mutant `M-R-mutants-protege-1` ; identifiants du PRD inchangés ; E0.1 passe de S·2 à M·3. Toute story qui déclare un `M-FR-E*` ou `M-NFR-E*` dépend de E0.1 (déjà le cas) | E0.1 ; conventions « Mutants » |
| C-2 | **Décision du PO** : dérogation tracée, E0.2 tient lieu de contrat écrit en conception (élément 0 de `skills/contrat-api.md`), en premier, avant tout code du domaine ; aucune maquette n'en dépend | § « Dérogation : contrat écrit en conception » ; E0.2 ; registre, arbitrages |
| C-3 | Table « cas de refus → acte qui refuse → code » ; I-7 et I-8 gardés **à la proposition et à l'enregistrement** ; deux codes ajoutés à 0.5.0 (`titre_deja_ouvert`, `organe_inadmis`), les autres cas sur des codes existants avec leur précédent (`conflit_de_version` pour un objet existant, `schema_invalide` pour une charge incohérente) | § « Table des refus » ; E0.2 (six codes nouveaux) ; E1.1, E3.1, E2.1 |
| C-4 | `@security` « jeton porteur d'une autre portée `entite:*` → `hors_portee` » dans les six stories d'acte ; `M-SEC-014-3` sur la table des portées (E3.1) ; SEC-015 testé pour proposer (E3.1), constater (E3.2) et enregistrer (E2.1) sous le titre d'autrui | E1.1, E1.2, E3.1, E3.2, E2.1, E4.1 |
| C-5 | « Titre clos » et `M-SEC-015-2` retirés de E3.1, déplacés en E2.1 (titre clos par `MembreRetire` ou `MandatClos`), comme les refus `objet_clos` à la proposition | E3.1, E2.1 |
| C-6 | E5.1 projette explicitement les onze faits (un test par fait) et dépend de E2.1, E1.2 et E4.1 ; vague 4 ; chemin critique à 9 stories | E5.1 ; « Ordre proposé et vagues » |
| C-7 | Script seul `harness/contrat-non-rupture.py` (joué par `run-contrat.sh`, distinct de `contrat-schemas.py`, règle « sans dérive ») ; `M-NFR-E05-1` à `-5` le désignent seul | E0.2 |
| F-1 | `M-SEC-014-2` tué par `script:harness/autotest-royaume.py` (nouveau, appelé par `autotest.sh`) | E5.2 |
| F-2 | `M-SEC-020-3` tué par `entite-http::refus_journalise_sans_charge` seul | E5.2 |
| F-3 | `M-ADR-022-1` nomme `entite-postgres`, comme le `@edge` | E0.1 |
| F-4 | `M-SEC-010-3` ajouté (la table commande → fait fait produire `ResultatConstate` à `Voter`) | E3.2 |
| F-5 | Tests de E6.1 nommés : `harness/regles-nommees.py`, joué par le gate `a-confirmer` ; son `@negative` dans `harness/autotest.sh` (gate `harnais`) | E6.1 |
| F-6 | Chaque règle nommée porte sur sa ligne le marquage que relève le gate `a-confirmer` ; `regles-nommees.py` rougit sur une règle qui ne le porte pas | E6.1 |
| F-7 | Mutants d'absence `M-FR-E05-2` (dernier membre) et `M-FR-E06-3` (un administrateur seul) | E2.1 |
| F-8 | « Jeton d'un autre royaume » : tenu par le vérificateur de la tranche (`kongruenz-keycloak`), en amont de l'aiguillage vers le module ; renvoi écrit ; en grappe, E5.2 rejoue un jeton signé par une clé étrangère (correction du Validateur à la revalidation) | E1.1, E5.2 |

## Dérogation : contrat écrit en conception (C-2, décision du PO du 2026-12-20)

`skills/contrat-api.md`, élément 0, demande qu'à la sortie de BMAD le dépôt contienne le fichier
OpenAPI de toutes les routes métier. Ici, la version 0.5.0 de `docs/contrat/openapi.yaml` n'est pas
écrite en conception : l'architecture (§ 9.1, § 9.2) en fixe le contenu en prose, et **la story E0.2
l'écrit**. Le PO accepte cette dérogation, tracée au registre (`PROJET.md`, « Arbitrages ») :

- E0.2 **tient lieu de contrat écrit en conception** : elle vient en premier, juste après le
  squelette vide (E0.1), **avant tout code du domaine** ; aucune story du domaine ne commence avant
  son acceptation (dépendance déclarée par E1.1, donc par toutes les suivantes) ;
- **aucune maquette ni aucun consommateur n'en dépend** (archétype stateful api-first, Frontend
  hors scope ; le cockpit ne reçoit qu'une proposition de lecture, en E5.1) ;
- rien n'est renvoyé à la génération depuis le code : ADR-013 s'applique tel quel (schémas écrits à
  la main, le code rejoint le fichier) ;
- à l'acceptation de E0.2, les noms sont figés (A-2) ; tout changement ensuite est un arrêt.

## Conventions communes à toutes les stories

- **Tailles** (abaque, `skills/abaque-cout-capacite.md`) : S = 0,5 j, M = 0,75 j, L = 1 j d'horloge,
  donc de **supervision** ; **tours** = cycles rouge/vert/bleu estimés, donc **passes d'agent**
  (coût modèle). Chaque tour inclut les deux revues des gardiens de tags (fin du rouge, bleu ;
  `pilote/roles/gardien-de-tags.md`) : `@happy` relu par le PO, `@negative`/`@edge` par le testing
  engineer, `@security` par l'architecte sécurité puis l'AppSec.
- **Définition du fini commune** : tests des quatre classes verts ; `bash harness/ci.sh` vert ;
  mutants déclarés de la story ajoutés à `tests/mutants/catalogue.toml` et **tués** ; contrat et doc
  vivante à jour ; non-régression de l'associé et du déploiement (NFR-E11) ; aucun point de
  l'inventaire `docs/pilotage/a-confirmer.md` supposé vrai ; branche `story/<id>-<slug>`, rien de
  fusionné sur `main` sans acceptation du PO.
- **Ordre des couches** dans chaque story : domaine (`entite-domain`) → cas d'usage
  (`entite-application`) → adaptateurs (`entite-http`, ponts du binaire, `associe-http` pour la
  lecture) → contrat (relu, jamais changé après E0.2 sinon arrêt).
- **Traçabilité `SEC`** : chaque test `@security` cite l'identifiant qu'il prouve (nom ou
  commentaire du test, usage de la tranche). Chaque mutant porte la clé `cwe` quand l'architecture
  en cite une (§ 13), lue par la veille de Foyer, ignorée par le gate.
- **Mutants et plafond de cinq par règle** : une exigence ou une règle garde de un à cinq mutants
  (`skills/cycle-dev.md`). Pour SEC-014 (onze actes), le contrôle commun est déclaré sous
  `M-SEC-014-n` ; le mutant « ajouter `Agent` à la ligne de l'acte » de chaque commande est déclaré
  sous la FR de l'acte (`M-FR-E0x-n`, `cwe = "CWE-862"`), ce qui tient NFR-E01 (« un mutant par
  contrôle ») sans dépasser le plafond.
- **Clé `protege`** : un mutant `M-FR-E01-n` porte `protege = "FR-E01"`, un `M-NFR-E05-n`
  `protege = "NFR-E05"` (identifiants du PRD, tels quels). Le gate ne les admet qu'une fois le motif
  `PROTEGE` élargi par E0.1 (C-1) : aucun mutant `M-FR-E*` ni `M-NFR-E*` n'entre au catalogue avant.
  Sélection : un crate, un filtre (`crate::test`) ou `script:harness/<script>` ; un mutant de ce
  document la nomme quand elle n'est pas le crate du fichier muté (script, filtre, autre crate),
  et une seule quand un « ou » laisserait le choix ; sinon, le gate juge la sélection écrite au
  catalogue (rouge si elle ne tue pas).
- **Idempotence** (NFR-E04) : pour chaque commande, un test `@edge` rejoue le même message 100 fois
  en concurrence (magasin en mémoire) et constate un fait, une entrée d'audit.
- **Codes de refus** : ceux du contrat 0.5.0 écrits par E0.2 (existants d'abord, puis six nouveaux :
  `sans_titre`, `voix_deja_exprimee`, `decision_non_adoptee`, `plafond_affaibli`, et depuis la v0.2
  `titre_deja_ouvert`, `organe_inadmis`), sans écho de la charge ; chaque cas est fixé par la
  « Table des refus » ci-dessous.
- **Points d'arrêt** : aucun n'est prévu par l'architecture (§ 14 : A-4, A-6). Toute story s'arrête
  et remonte au registre (« 🔴 En attente », deux options) si : le test de non-rupture contre 0.4.0
  rougit ; une migration apparaît (même additive, elle se signale ; non additive, arrêt) ; une
  dépendance hors `ADR-016` est nécessaire ; une règle de droit semble requise ; un nom de type ou
  de flux doit changer après E0.2 (A-2).
- **Données** : personnes fictives en identifiants opaques, entité fictive (A-5, NFR-E07) ; aucun
  nom de personne nulle part.

## Table des refus : cas → acte qui refuse → code (C-3, v0.2)

Codes existants d'abord (architecture § 9.2 : ils servent partout où ils suffisent), avec le
précédent de la tranche quand il y en a un : un objet qui existe déjà → `conflit_de_version`
(`ErreurDomaine::ObjetExistant` du déploiement, proposition déjà ouverte de l'associé) ; une charge
bien formée dont le domaine juge la forme incohérente → `schema_invalide`
(`ErreurDomaine::RevisionHorsForme` du déploiement). Deux cas n'ont aucun code qui dise ce qu'ils
sont : `titre_deja_ouvert` et `organe_inadmis` **entrent dans la liste des codes de 0.5.0 écrite
par E0.2** (ajout seul, avant son acceptation ; l'architecture § 9.2 en reçoit la mention au
prochain amendement, sans autre changement).

**Règle d'acte pour I-7 et I-8 (et les autres gardes d'état).** Une garde qui dépend de l'état est
jugée **deux fois** : à `ProposerDecision`, contre l'état à la proposition (aucune décision qu'on
sait déjà inexécutable n'est mise aux voix) ; puis à l'enregistrement, contre l'état à
l'enregistrement (l'état a pu changer entre les deux, par une autre décision exécutée). Une
décision adoptée que l'enregistrement refuse ainsi reste `close`, `adoptee` et non exécutée
(`executee_a` absent) : rien ne l'exécute ni ne la rejette d'office (I-12) ; une correction est une
nouvelle décision (`corrige`). Les gardes de forme (organe d'un type admis, identifiant neuf)
sont jugées aux deux actes de même.

| # | Cas | Acte qui refuse | Code | Garde posée en | Testé en |
|---|---|---|---|---|---|
| R-1 | Jeton absent, invalide, expiré, révoqué, signé par un autre royaume | les onze actes (vérificateur de la tranche, avant l'aiguillage) | `jeton_absent`, `jeton_invalide`, `jeton_expire`, `jeton_revoque` | tranche (existant) | E1.1 (renvoi), E5.2 |
| R-2 | Jeton sans la portée de l'acte, ou porteur d'une autre portée `entite:*` seulement | chaque acte | `hors_portee` | E1.1 (table des portées), complétée par chaque story d'acte | chaque story d'acte |
| R-3 | Niveau du jeton sous le plafond effectif de la chaîne | chaque acte | `niveau_insuffisant` | E1.1 ; plafond d'organe E4.1 | E1.1, E4.1 |
| R-4 | Nature autre que `Personne` (`Agent`, `Service`) | chaque acte | `acteur_non_humain` (habilitation du noyau, exigence `personne_seulement` tirée de la table des actes, I-1 ; la garde de nature du domaine, en second, rend `nature_non_admise`) | E1.1, une ligne par story d'acte | chaque story d'acte |
| R-5 | Type ou charge hors forme ; type ↔ charge discordants | chaque acte | `schema_invalide` (existant : `type_inconnu`, `vocabulaire_incompatible` pour le type) | E0.2, E1.1 | E0.2, E1.1 |
| R-6 | `ProposerConstitution` sur un `entite_id` qui existe déjà (rejouée sous un autre `message_id`) | `ProposerConstitution` | `conflit_de_version` | E1.1 | E1.1 |
| R-7 | Administrateur initial hors des fondateurs cités (I-5, QA-3) ; nombre de `qualites` différent du nombre de fondateurs ; même identifiant d'organe, de qualité ou de mandat répété dans la charge, ou égal à `entite_id` (PO, 2026-12-29) | `ProposerConstitution` | `schema_invalide` | E1.1 | E1.1 |
| R-8 | Consentement, proposition, voix, constat ou enregistrement sur une entité inconnue | l'acte | `objet_inconnu` | E1.1 (puis chaque story) | E1.1, E3.1, E2.1 |
| R-9 | Consentement d'une personne non citée (I-4) | `ConsentirConstitution` | `sans_titre` | E1.1 | E1.1 |
| R-10 | Proposer, voter ou constater sans titre ouvert dans l'organe, ou sous le titre d'une autre personne, ou d'un autre organe (I-9, SEC-015) | `ProposerDecision`, `Voter`, `ConstaterResultat` | `sans_titre` | E3.1 (résolution du titre), E3.2 | E3.1, E3.2 |
| R-11 | Même cas sous un titre **clos** (qualité close par `MembreRetire`, mandat clos par `MandatClos`) | `ProposerDecision`, `Voter`, `ConstaterResultat` | `sans_titre` | **E2.1** (garde « titre ouvert » ajoutée à la résolution du titre de E3.1) | **E2.1** (premier fait qui clôt un titre, C-5) |
| R-12 | Enregistrer sans voix dans l'organe qui a décidé, ou sous le titre d'autrui (QA-2, SEC-015) | les six enregistrements | `sans_titre` | E2.1 | E2.1, E1.2, E4.1 |
| R-13 | Organe de la décision inconnu de l'entité ; décision inconnue (voix, constat, enregistrement) ; `corrige` qui ne désigne aucune décision de l'entité. **Qui ne tient aucun titre dans l'entité constituée, ou cite celui d'autrui, reçoit `sans_titre`** (PO, 2026-12-29). De même dans une entité en constitution, où aucun titre n'est ouvert (I-3 ; PO, 2026-12-29) | `ProposerDecision`, `Voter`, `ConstaterResultat`, enregistrements | `objet_inconnu` | E3.1 | E3.1, E3.2, E2.1 |
| R-14 | `decision_id` déjà pris dans l'entité ; `qualite_id` (admettre) ou `mandat_id` (ouvrir) déjà utilisé dans l'entité, fût-ce par un objet d'un autre genre (PO, 2026-12-28). Deux de ces identifiants égaux dans une même proposition, ou `decision_id`, `qualite_id` ou `mandat_id` égal à `entite_id` : `schema_invalide`, comme en R-7 (PO, 2026-12-29) | `ProposerDecision` ; pour `qualite_id` et `mandat_id`, aussi `AdmettreMembre` / `OuvrirMandat` (garde de forme, règle d'acte) | `conflit_de_version` | E3.1 ; E2.1 (enregistrement) | E3.1 ; E2.1 (identifiant pris entre la proposition et l'enregistrement) |
| R-15 | Objet qui cite une qualité, un mandat ou un organe inconnus de l'entité (`retirer_membre`, `clore_mandat`, `ouvrir_mandat`, `durcir_plafond`) | `ProposerDecision` ; et l'enregistrement | `objet_inconnu` | E3.1 ; E2.1, E4.1 | E3.1, E2.1, E4.1 |
| R-16 | Objet qui cite une qualité **déjà close** (`retirer_membre`) ou un mandat **déjà clos** (`clore_mandat`) | `ProposerDecision` et `RetirerMembre` / `CloreMandat` | `objet_clos` | **E2.1** (proposition et enregistrement) | **E2.1** (une qualité ou un mandat clos n'existe qu'à partir de E2.1) |
| R-17 | **I-7** : `admettre_membre` pour une personne qui tient déjà une qualité ouverte | `ProposerDecision` et `AdmettreMembre` | `titre_deja_ouvert` *(nouveau)* | E3.1 (proposition), E2.1 (enregistrement) | E3.1 (fondateur), E2.1 (admis entre la proposition et l'enregistrement) |
| R-18 | **I-8** : `ouvrir_mandat` pour une personne qui tient déjà un mandat ouvert dans cet organe | `ProposerDecision` et `OuvrirMandat` | `titre_deja_ouvert` *(nouveau)* | E3.1, E2.1 | E3.1 (administrateur initial), E2.1 |
| R-19 | **I-8, QP3** : `ouvrir_mandat` dans l'assemblée générale | `ProposerDecision` et `OuvrirMandat` | `organe_inadmis` *(nouveau)* | E3.1, E2.1 | E3.1, E2.1 |
| R-20 | Voter ou constater sur une décision `close` (I-11) | `Voter`, `ConstaterResultat` | `objet_clos` | E3.2 | E3.2 |
| R-21 | Seconde voix différente sous le même titre (I-10) ; même valeur renvoyée : sans effet, aucun refus | `Voter` | `voix_deja_exprimee` | E3.1 | E3.1 |
| R-22 | Décision citée non close, `rejetee`, `sans_suite` ou déjà exécutée (I-13) | les six enregistrements | `decision_non_adoptee` | E2.1 | E2.1, E1.2, E4.1 |
| R-23 | Enregistrement différent de l'objet décidé, champ à champ (I-13) ; décision d'un autre objet ; décision d'une autre entité | les six enregistrements | `cible_differente` (autre entité : `objet_inconnu`, la décision n'est pas dans le flux) | E2.1 | E2.1, E1.2, E4.1 |
| R-24 | Plafond demandé plus lâche que celui de l'entité ou que le plafond courant de l'organe, ou sous le niveau requis (I-14) | `ProposerDecision` (`durcir_plafond`) et `DurcirPlafond` | `plafond_affaibli` | E4.1 (aux deux actes) | E4.1 |
| R-25 | Deux commandes concurrentes sur la même version du flux | chaque acte | `conflit_de_version` (renvoyée par le client) | E1.1 | chaque story d'acte (`@edge`) |
| R-26 | Signataire indisponible (NFR-E03) | chaque acte | `signataire_indisponible`, rien d'écrit | E1.1 | E1.1 |

## Épopée E0 — Le module d'entité existe et est jugé · Must *(Sprint 0 de la release, habilitant)*

### Story E0.1 — Squelette du module d'entité, lié au binaire, règle V5 élargie, motif `protege` élargi
- **En tant que** associé ou agent, **je veux** trois crates vides du module d'entité jugés par les
  gates et liés au binaire, et un gate `mutants` qui admet les identifiants du PRD **afin que**
  chaque story suivante boucle dès son premier tour.
- **Exigences couvertes** : NFR-E10 ; ADR-022 § 4 (A-3) ; QP6 ; C-1 (décision du PO du 2026-12-20 :
  le motif s'élargit, les identifiants du PRD restent tels quels).
- **Critères (Gherkin)** :
  - `Étant donné les crates modules/entite/entite-domain, entite-application et entite-http, quand je lance bash harness/verify.sh, bash harness/run-lint.sh et bash harness/run-tests.sh, alors les trois sont formatés, sans avertissement, testés, et le code de sortie est 0.`
  - `Étant donné kongruenz-monolith qui lie les trois crates, quand verify juge la règle V5, alors elle est verte, et son libellé comme celui d'AGENTS.md nomment exactement entite-domain, entite-application et entite-http en plus de la liste de la tranche.`
  - `Étant donné entite-domain, alors il ne dépend que de kongruenz-kernel et de thiserror (V2).`
  - `Étant donné le motif PROTEGE de harness/mutants.py élargi à ^(SEC-\d{3}|R-[\w.-]+|FR-\d+[\w.-]*|FR-E\d{2}|NFR-E\d{2}|ADR-\d+|DoD-\d)$, quand un catalogue déclare protege = "FR-E01" ou protege = "NFR-E05", alors il est lu (aucune erreur de forme) ; quand il déclare protege = "FR-E1", "NFR-E5", "NFR-05" ou "FR-EX01", alors le gate sort en code 4 (catalogue mal formé).`
  - `Le message d'erreur de la clé protege et le libellé du gate mutants d'AGENTS.md nomment les deux formes ajoutées ; les 119 mutants existants restent tués.`
- **Classes de tests** :
  - `@happy` — dépôt avec le squelette : `verify`, `lint`, `unit` verts ; le binaire construit et démarre, `/sante` inchangé ; un mutant du mini-dépôt déclaré `protege = "FR-E01"`, puis `"NFR-E05"`, est joué et tué (code 0).
  - `@negative` — une dépendance d'infrastructure ajoutée à `entite-domain` → V2 rouge ; une dépendance de `entite-domain` vers `associe-*` ou `deploiement-*` → rouge (les OS ne dépendent pas l'un de l'autre) ; `protege` faux (`FR-E1`, `NFR-E5`, `NFR-05`, `FR-EX01`) → code 4, un cas chacun.
  - `@edge` — un quatrième crate `entite-postgres` lié au binaire → V5 rouge (A-3 : rien d'autre) ; squelette sans aucune route d'entité : `POST /v1/commandes` refuse un type inconnu comme avant ; `protege = "FR-E40"` et `"NFR-E13"` (bornes hautes du PRD) admis ; `"FR-001"` (forme de la tranche) toujours admis.
  - `@security` — le binaire ne lie aucun crate hors de la liste V5 (autotest de la tranche) ; aucun lien hors du dépôt (V6) ; le motif élargi n'admet rien d'autre que les deux formes ajoutées (les quatre identifiants faux le prouvent), le gate garde donc son pouvoir de rougir.
- **Mutants déclarés** :
  - `M-ADR-022-1` (ajoute le crate `entite-postgres` à la liste V5 de `harness/verify.sh`, le nom même du `@edge` ; tué par `script:harness/autotest-tranche.sh`).
  - `M-R-mutants-protege-1` (`protege = "R-mutants-protege"` ; dans `harness/mutants.py`, le motif `PROTEGE` élargi remplacé par `re.compile(r"^.+$")` ; tué par `script:harness/autotest-protege.sh`). La convention du dépôt déclare un mutant pour chaque règle du harnais qui sait rougir (`R-LETTRE-5`, `R-03b-gosu`) : celle-ci en a un.
- **Couches** : CI (harnais : `verify.sh`, `mutants.py`, nouveau `harness/autotest-protege.sh` sur le mini-dépôt de `harness/mini-depot.sh`, appelé par `harness/autotest.sh` comme les autres autotests ; `harness/autotest-tranche.sh` reçoit deux cas, les trois crates `entite-*` nommés passent et `entite-postgres` lié rougit « V5 », sans quoi `M-ADR-022-1` survivrait ; `AGENTS.md`) → assemblage (`apps/kongruenz-monolith/Cargo.toml`). Aucun domaine. **Aucune modification de `harness/mutants.py` en conception** : elle vient en fabrication, dans cette story.
- **Gates** : `verify`, `lint`, `unit`, `harnais`, `mutants`.
- **Dépendances** : aucune (première story de la release). Toutes les stories qui déclarent un `M-FR-E*` ou un `M-NFR-E*` en dépendent.
- **Points d'arrêt** : aucun prévu (V5 décidée par le PO, A-3 ; motif décidé par le PO, C-1).
- **Estimation** : **M** (0,75 j de supervision) · **3 tours** *(v0.1 : S · 2 ; + l'élargissement du motif, son autotest et son mutant)*.

### Story E0.2 — Contrat 0.5.0 en ajout seul, noms figés (A-2), test de non-rupture
- **Dérogation tracée (C-2, décision du PO du 2026-12-20)** : cette story **tient lieu de contrat
  écrit en conception** (`skills/contrat-api.md`, élément 0). Elle passe en premier, juste après le
  squelette vide, **avant tout code du domaine** ; aucune maquette n'en dépend. Voir le § « Dérogation :
  contrat écrit en conception ».
- **En tant que** cockpit ou consommateur du contrat, **je veux** les types de l'entité écrits
  avant tout code du domaine et le contrat 0.4.0 gardé intact **afin que** le code rejoigne le
  fichier (ADR-013) et que rien ne casse.
- **Exigences couvertes** : NFR-E05, NFR-E06, NFR-E07 (exemples), SEC-019, SEC-020 (bornes),
  SEC-021 ; I-16 ; NFR-E11 (bras `None` de l'associé et du déploiement) ; A-2, QA-5 ; C-2 (dérogation), C-3 (codes), C-7 (script de non-rupture).
- **Critères (Gherkin)** :
  - `Étant donné docs/contrat/openapi.yaml en version 0.5.0, alors il ajoute les 22 valeurs entite.entite.<Nom> de TypeMessage (rattachées à ADCON), la valeur entite.entite de FluxType, les 11 charges fermées de l'architecture § 9.2, les types Entite et DecisionOrgane, les routes GET /v1/entites/{entite_id} et GET /v1/entites/{entite_id}/decisions/{decision_id}, et les six codes de refus nouveaux (sans_titre, voix_deja_exprimee, decision_non_adoptee, plafond_affaibli, titre_deja_ouvert, organe_inadmis ; table des refus) ; chaque nouveau schéma a additionalProperties: false, ses exemples et ses contre-exemples.`
  - `Étant donné la copie figée docs/contrat/reference/openapi-0.4.0.yaml dont l'empreinte SHA-256 égale celle du fichier au tag tranche-1, quand harness/contrat-non-rupture.py compare 0.5.0 à cette copie, alors il est vert et écrit une ligne « ✓ » par règle de l'architecture § 9.4 ; tout retrait ou changement listé au § 9.4 le rend rouge.`
  - `Le test de non-rupture vit dans ce script seul (C-7) : bash harness/run-contrat.sh le joue après harness/contrat-schemas.py (règle « sans dérive »), et aucun des deux ne fait le travail de l'autre.`
  - `Étant donné les types Rust de kongruenz-contrat (deny_unknown_fields), alors chaque exemple est accepté et chaque contre-exemple refusé par le schéma et par serde, à l'identique.`
  - `Étant donné l'exemple de chaque charge, alors il est refusé par chacun des autres schémas de charge, ceux de 0.4.0 compris (exclusivité deux à deux, Charge untagged).`
  - `Les match exhaustifs de associe-application et de deploiement-application reçoivent les nouvelles variantes dans leur bras sans effet ; leurs tests et mutants restent verts.`
  - `Étant donné les deux routes de lecture montées par associe-http, quand je les lis sans jeton valide, alors 401 ; avec un jeton valide, alors 404 objet_inconnu tant qu'aucune entité n'existe, l'identifiant fût-il hors forme. Le statut HTTP des six codes suit la règle de L3b-3 : sans_titre 403, les cinq autres 422. (Décision du PO du 2026-12-22 : E0.2 monte les routes, E5.1 y branche la vue.)`
- **Classes de tests** :
  - `@happy` — un exemple par charge et par type de lecture, accepté des deux côtés ; tous les exemples et contre-exemples existants (108 fichiers de `docs/contrat/exemples/` au 2026-12-20) passent inchangés ; non-rupture verte ; les six codes nouveaux présents dans `Refus.code`, chacun avec un exemple de refus.
  - `@negative` — champ en trop, forme hors liste (`fr`, `sas`), voix ou résultat hors liste, objet de décision hors des sept types, titre de type inconnu, `Personne` hors motif, UUID mal formé → refusés des deux côtés.
  - `@edge` — `fondateurs` à 1 et à 16 acceptés, à 0 et à 17 refusés, doublon refusé ; `administrateurs_initiaux` vide et à 16 acceptés, à 17 refusé ; `plafond` à 1 et 3 acceptés, 0 et 4 refusés ; listes de la vue à 200 éléments acceptées, à 201 refusées ; versions de forme à 200 acceptées, à 201 refusées ; `corrige` présent ou absent (bornes : QS-1, tranchée par le PO le 2026-12-20).
  - `@security` — SEC-019 : un champ `survenu_le`, `date` ou `acteur` glissé dans chaque charge est refusé ; SEC-021 : exclusivité deux à deux prouvée, et le test qui parcourt les types de charge échoue sur un champ texte non contraint ; SEC-020 : chaque tableau a un `maxItems` (contre-exemple par tableau) ; NFR-E07 : aucun exemple ne porte de nom de personne.
- **Mutants déclarés** :
  - `M-NFR-E05-1` à `M-NFR-E05-5` (`protege = "NFR-E05"`, admis par E0.1 ; dans `docs/contrat/openapi.yaml`, sur la copie du gate : retire un chemin ; retire une valeur d'énumération de 0.4.0 ; change un `additionalProperties` ; ajoute un champ requis à un schéma de 0.4.0 ; change une borne d'une propriété de 0.4.0) ; chacun **tué par `script:harness/contrat-non-rupture.py` seul**, jamais par le gate `contrat` entier : la règle « sans dérive » de `contrat-schemas.py` ne peut donc pas les tuer à sa place (C-7).
  - `M-SEC-021-1` (dans `docs/contrat/schemas/Commande.1.json`, retire un champ requis d'une charge pour qu'elle recouvre une autre ; tué par le test d'exclusivité, sélection `kongruenz-contrat` ; `cwe = "CWE-20"`).
  - `M-SEC-019-1` (dans `docs/contrat/schemas/Commande.1.json`, ajoute une propriété facultative `survenu_le` à `ChargeAdmettreMembre` ; tué par son contre-exemple, sélection `kongruenz-contrat::exemples_et_contre_exemples` ; `cwe = "CWE-345"`).
  - `M-SEC-020-1` (dans `docs/contrat/schemas/Commande.1.json`, retire le `maxItems` de `fondateurs` ; tué par son contre-exemple, sélection `kongruenz-contrat::exemples_et_contre_exemples` ; `cwe = "CWE-770"`).
  - *(Validateur, revalidation : ces trois mutants visent la forme autonome que lisent les tests Rust, comme `M-ADR-019-1` à `-3` et `M-SEC-003-3` ; posés sur `openapi.yaml`, ils ne seraient vus que par la règle « sans dérive », hors de leur sélection, et survivraient.)*
  - `M-SEC-021-3` (retire `deny_unknown_fields` du type Rust `ChargeVoter` ; tué par les tests de `kongruenz-contrat` ; `cwe = "CWE-20"`). *(Validateur : renuméroté depuis `M-ADR-013-6`, ADR-013 tenant déjà cinq mutants au catalogue.)*
- **Couches** : contrat (`docs/contrat/`, schémas, exemples, copie figée ; `harness/contrat-non-rupture.py`, appelé par `harness/run-contrat.sh`) → forme autonome des schémas (`harness/contrat-schemas.py` : `Entite` et `DecisionOrgane` ajoutés à `RACINES`) → types de transport (`crates/kongruenz-contrat`, `table_vocabulaires_entite` ; `registre()` du test `tests/contrat.rs` reçoit les deux types de lecture) → bras sans effet de `associe-application` et `deploiement-application` → adaptateur `associe-http` (les deux routes montées, statuts des six codes ; décision du PO du 2026-12-22). Aucun domaine d'entité (il vient après, A-2).
- **Gates** : `contrat`, `unit`, `lint`, `verify`, `mutants`, `doc-vivante` et `a-confirmer` (non-régression).
- **Dépendances** : E0.1.
- **Points d'arrêt** : **le test de non-rupture rouge sur un type de 0.4.0 est un arrêt** (A-4). À l'acceptation de E0.2, les 22 noms et le flux `entite.entite` sont figés (A-2) : les changer ensuite est un arrêt. Les bornes figées par 0.5.0 sont celles de QS-1, tranchée par le PO le 2026-12-20 : au plus 16 fondateurs, 0 à 16 administrateurs initiaux, 200 éléments par liste de la vue, 200 versions de forme.
- **Estimation** : **L** (1 j) · **6 tours** *(v0.1 : L · 5 ; + deux codes et le script de non-rupture à part ; le Validateur jugeait 5 tours tendus)*.

## Épopée E1 — L'entité et ses organes · Must

### Story E1.1 — Constituer une entité fictive « Belgique / ASBL », ses deux organes et l'organe désigné
- **En tant que** associé fondateur, **je veux** proposer la constitution d'une entité en citant
  ses fondateurs, puis que chacun y consente, **afin qu'**une personne morale fictive existe, avec
  ses deux organes, ses membres fondateurs et ses administrateurs initiaux.
- **Exigences couvertes** : FR-E01, FR-E03, FR-E02 (identité opaque, I-2), FR-E20 (porteur du
  plafond de l'entité) ; NFR-E01, NFR-E02, NFR-E03, NFR-E04 ; SEC-014, SEC-019, SEC-021 ;
  I-1 à I-6, I-16 ; QP1, QA-1, QA-3 ; table des refus R-1 à R-9, R-25, R-26.
- **Critères (Gherkin)** :
  - `Étant donné une personne A qui propose la constitution de l'entité E (forme be/asbl, plafond 3) en citant les fondateurs A et B et l'administrateur initial A, quand A puis B consentent, alors E est constituee au dernier consentement, porte exactement un organe assemblee_generale et un organe organe_administration, l'organe désigné, deux qualités de membre ouvertes et le mandat de A dans l'organe d'administration ; le flux entite.entite/E compte trois entrées chaînées et signées, vérifiées intactes.`
  - `Étant donné une constitution dont B n'a pas consenti, alors E reste en_constitution : aucune qualité, aucun mandat.`
  - `Étant donné une commande de l'entité, alors le plafond passé au noyau comme Plafonds.entite est relu de l'agrégat replié (le plafond proposé pour les actes de constitution), jamais de l'enveloppe.`
  - `La date de chaque fait est survenu_le du serveur ; l'acteur est le sujet du jeton.`
  - `La vue de l'associé (GET /v1/faits) ignore les faits de l'entité ; PageFaits.chaine garde son sens.`
- **Classes de tests** :
  - `@happy` — deux fondateurs, deux consentements, une entité, deux organes, deux qualités, un mandat initial, chaîne intacte (flux 1 du PRD § 9).
  - `@negative` — consentement sur une entité inconnue → `objet_inconnu` (R-8) ; consentement d'une personne non citée → `sans_titre` (R-9) ; administrateur initial qui n'est pas un fondateur cité (QA-3), nombre de `qualites` différent du nombre de fondateurs, identifiant d'organe, de qualité ou de mandat répété dans la charge → `schema_invalide` (R-7) ; proposition rejouée sous un autre `message_id` sur une entité qui existe → `conflit_de_version` (R-6, précédent de l'objet existant) ; charge d'un autre type sous `ProposerConstitution` → `schema_invalide` (R-5, concordance). Rien d'écrit dans chaque cas. Au début de la story, avant le branchement du module : une commande `entite.entite.*` postée sur `/v1/commandes` est refusée `type_inconnu`, rien d'écrit (revue du gardien, E0.2) ; ce test est remplacé quand le module est branché, et reste vrai pour les types d'entité pas encore servis. I-2 : le repli refuse un fait dont l'`entite_id` diffère de celui du flux (classé ici par le gardien, 2026-12-22 : aucune exigence `SEC-xxx` ne le porte).
  - `@edge` — **un seul fondateur cité, qui consent seul : entité constituée** (asbl-deux-membres non codée) ; `administrateurs_initiaux` vide accepté ; second consentement du même fondateur sans effet (I-4) ; même message 100 fois en concurrence, un fait ; deux consentements concurrents : l'un reçoit `conflit_de_version`, renvoyé, l'entité est constituée ; deux constitutions concurrentes de deux `entite_id` : deux entités distinctes.
  - `@security` — SEC-014 : jetons `Agent` et `Service` porteurs de `entite:constituer` refusés sur les deux commandes → `acteur_non_humain` (R-4), rien d'écrit ; jeton sans la portée, et jeton porteur d'une autre portée `entite:*` seulement (`entite:voter`) → `hors_portee` sur les deux commandes (R-2, C-4) ; NFR-E02 : jeton expiré, de niveau insuffisant, révoqué → refus typé, journalisé sans le jeton ; jeton signé par un autre royaume : refusé `jeton_invalide` par le vérificateur de la tranche avant tout aiguillage vers le module (`kongruenz-keycloak`, tests existants `algorithmes_refuses_et_autre_royaume` et `jeton_d_un_autre_royaume_refuse`), donc sans test propre au module ici ; en grappe, E5.2 rejoue un jeton signé par une clé étrangère au royaume (F-8) ; SEC-019 : aucun champ de la charge ne fixe date ni acteur ; SEC-021 : la concordance type ↔ charge est vérifiée par le cas d'usage ; NFR-E03 : signataire indisponible → refus, aucune entrée partielle.
- **Mutants déclarés** :
  - `M-SEC-014-1` (l'exigence `personne_seulement` n'est plus tirée de la table des actes, forcée à faux ; `cwe = "CWE-862"`).
  - `M-FR-E01-1` (`Agent` ajouté à la ligne `ProposerConstitution` ; `cwe = "CWE-862"`), `M-FR-E01-2` (idem `ConsentirConstitution` ; `cwe = "CWE-862"`).
  - `M-FR-E01-3` (constituée au premier consentement au lieu du dernier), `M-FR-E01-4` (consentement d'une personne non citée admis ; `cwe = "CWE-863"`), `M-FR-E01-5` (administrateur initial hors des fondateurs admis).
  - `M-SEC-021-2` (concordance type ↔ charge retirée du cas d'usage ; `cwe = "CWE-20"`).
  - `M-FR-E30-1` (la vue de l'associé applique les faits de l'entité), avancé de E5.1 : E1.1 écrit les premiers faits de l'entité (TE-E07, 2026-12-22).
  - Ajoutés au vert (demande du coordinateur, 2026-12-22) : `M-SEC-014-4` (idempotence lue avant les droits ; `cwe = "CWE-862"`), `M-SEC-017-4` (plafond de l'entité non relu de l'agrégat ; `cwe = "CWE-863"`), `M-SEC-014-5` (droits non jugés avant la lecture du flux ; `cwe = "CWE-209"`).
- **Couches** : domaine (agrégat `Entite`, `Forme`, `Organe`, `Fondateur`, `TABLE_DES_ACTES` avec ses deux premières lignes, repli) → cas d'usage (traitement d'une commande sur le modèle du déploiement, table des portées `entite-application/src/portees.rs` avec sa ligne `entite:constituer`, idempotence, scellé) → adaptateurs (`entite-http` : `prend`/`executer` ; `PontEntite` au binaire, mêmes habilitations, révocations, signataire, horloge et magasin que l'associé) → contrat (relu, inchangé).
- **Gates** : `unit`, `mutants`, `lint`, `verify`, `contrat`, `doc-vivante` (flux 1 dans `docs/vivante/os-entite.feature`).
- **Dépendances** : E0.1, E0.2.
- **Points d'arrêt** : aucun prévu. Premier fait d'entité écrit, en données fictives seulement (A-5).
- **Estimation** : **L** (1 j) · **5 tours**.

### Story E1.2 — Réécrire la forme par décision adoptée, identité stable
- **En tant que** associé, **je veux** que la forme soit réécrite dans une nouvelle version par une
  décision adoptée, l'identifiant restant le même, **afin que** l'entité survive plus tard à une
  transformation sans perdre son histoire.
- **Exigences couvertes** : FR-E02 ; NFR-E01, NFR-E04 ; SEC-014, SEC-018 ; I-2, I-13 ; QP4 ; S7 ; table des refus R-2, R-4, R-12, R-22, R-23.
- **Critères (Gherkin)** :
  - `Étant donné une décision de l'assemblée générale close au résultat adoptee, d'objet reecrire_forme (be/asbl), quand une personne qui a voix dans cet organe enregistre ReecrireForme en la citant, alors FormeReecrite porte la version 2, l'identifiant de l'entité est inchangé, et la version 1 se relit dans l'agrégat replié et dans la chaîne.`
- **Classes de tests** :
  - `@happy` — forme courante relue en version 2, version 1 lisible, même `entite_id`.
  - `@negative` — décision non close, rejetée, sans suite ou déjà exécutée → `decision_non_adoptee` (R-22) ; décision d'un autre objet → `cible_differente` (R-23) ; enregistrant sans voix dans l'organe qui a décidé, ou sous le titre d'une autre personne → `sans_titre` (R-12).
  - `@edge` — deux réécritures successives : versions 1 et 2 lisibles, courante 3 ; enregistrement rejoué 100 fois en concurrence, un fait.
  - `@security` — SEC-014 : jeton `Agent` porteur de `entite:enregistrer` refusé → `acteur_non_humain` ; jeton porteur d'une autre portée `entite:*` seulement (`entite:proposer`) → `hors_portee` (C-4) ; aucune transformation de droit n'est exprimable (la seule forme représentable reste be/asbl ; asbl-transformation-sc non codée) ; I-2 : aucun fait ne change l'identifiant.
- **Mutants déclarés** : `M-FR-E02-1` (`Agent` ajouté à la ligne `ReecrireForme` ; `cwe = "CWE-862"`), `M-FR-E02-2` (la nouvelle forme écrase la version précédente au lieu de l'empiler), `M-FR-E02-3` (le repli accepte un fait d'un autre `entite_id` ; `cwe = "CWE-345"`).
- **Couches** : domaine (ligne `ReecrireForme`, versions de forme, garde I-13 réutilisée) → cas d'usage (portée `entite:enregistrer`) → adaptateurs (aiguillage du type) → contrat (relu).
- **Gates** : `unit`, `mutants`, `lint`, `verify`.
- **Dépendances** : E2.1 (garde I-13 commune), donc E3.2.
- **Points d'arrêt** : aucun prévu.
- **Estimation** : **S** (0,5 j) · **2 tours**.

## Épopée E3 — La décision d'organe · Must *(fabriquée avant E2 : l'admission cite une décision, QP2)*

### Story E3.1 — Proposer une décision et voter sous son titre
- **En tant que** personne qui a voix dans un organe, **je veux** soumettre une proposition à cet
  organe et y voter sous mon mandat ou ma qualité **afin que** chaque voix soit prouvée sous son
  titre, une seule par titre.
- **Exigences couvertes** : FR-E10, FR-E11 ; NFR-E01, NFR-E04 ; SEC-014, SEC-015, SEC-016 ;
  I-7 et I-8 (à la proposition), I-9, I-10, I-16 ; QP3, QP5 ; table des refus R-2, R-4, R-8, R-10,
  R-13 à R-15, R-17 à R-19, R-21.
- **Critères (Gherkin)** :
  - `Étant donné une entité constituée où A tient un mandat ouvert dans l'organe d'administration, quand A propose sous ce mandat une décision d'objet reference, alors DecisionProposee porte l'organe, l'objet de forme fermée et l'état proposee.`
  - `Étant donné une décision proposee à l'assemblée générale et B dont la qualité de membre est ouverte, quand B vote pour sous sa qualité, alors VoixExprimee porte la décision, la valeur et le titre.`
  - `Étant donné la voix de B déjà exprimée, quand B renvoie la même valeur, alors rien n'est écrit ; quand B envoie une valeur différente, alors voix_deja_exprimee et rien n'est écrit.`
  - `Étant donné une proposition dont l'objet est déjà inexécutable dans l'état courant, alors elle est refusée à la proposition avec le code de la table des refus (R-14, R-15, R-17 à R-19) et rien n'est écrit.`
- **Classes de tests** :
  - `@happy` — proposition auditée, visible `proposee` ; deux titulaires votent, deux voix tracées ; une proposition de chacun des sept objets acceptée dans un état où elle est exécutable.
  - `@negative` — proposer ou voter sans titre dans l'organe → `sans_titre` ; voter dans l'organe d'administration sous une qualité de membre, ou à l'assemblée générale sous un mandat → `sans_titre` (QP3, R-10) ; entité, décision ou organe inconnus de l'entité → `objet_inconnu` (R-8, R-13) ; objet qui cite une qualité, un mandat ou un organe inconnus (`retirer_membre`, `clore_mandat`, `ouvrir_mandat`, `durcir_plafond`) → `objet_inconnu` (R-15) ; `corrige` qui ne désigne aucune décision de l'entité → `objet_inconnu` (R-13) ; `decision_id` déjà pris, `qualite_id` ou `mandat_id` à créer déjà utilisé → `conflit_de_version` (R-14) ; `admettre_membre` d'un fondateur dont la qualité est ouverte → `titre_deja_ouvert` (R-17, I-7) ; `ouvrir_mandat` pour un administrateur initial dans l'organe d'administration → `titre_deja_ouvert` (R-18, I-8) ; `ouvrir_mandat` dans l'assemblée générale → `organe_inadmis` (R-19, I-8, QP3).
  - `@edge` — deux propositions de même objet coexistent, chacune son identifiant ; même voix 100 fois en concurrence, un fait ; deux voix concurrentes de deux titres : l'une reçoit `conflit_de_version`, renvoyée, deux voix au final ; `ouvrir_mandat` pour un membre qui n'a aucun mandat, accepté.
  - `@security` — SEC-014 : jetons `Agent` et `Service` porteurs de `entite:proposer` ou `entite:voter` refusés → `acteur_non_humain` ; jeton porteur de `entite:proposer` seul sur `Voter`, et de `entite:voter` seul sur `ProposerDecision` → `hors_portee` (C-4) ; SEC-015 : **voter et proposer sous le titre d'une autre personne** → `sans_titre` ; voter sous un titre d'un autre organe → `sans_titre` ; SEC-016 : la première voix est définitive ; aucun champ de texte libre n'existe (I-16, contrat). *(Le titre clos n'est pas testé ici : aucun fait ne clôt un titre avant E2.1, qui porte ce cas et son mutant, C-5.)*
- **Mutants déclarés** :
  - `M-FR-E10-1` (`Agent` ajouté à la ligne `ProposerDecision` ; `cwe = "CWE-862"`), `M-FR-E11-1` (idem `Voter` ; `cwe = "CWE-862"`).
  - `M-SEC-014-3` (dans la table des portées `entite-application/src/portees.rs`, la portée exigée par `Voter` remplacée par `entite:proposer` ; tué par le `@security` « `entite:proposer` seul sur `Voter` → `hors_portee` » ; `cwe = "CWE-285"`).
  - `M-SEC-015-1` (retire la comparaison « titulaire du titre = acteur de l'enveloppe » ; `cwe = "CWE-639"`), `M-SEC-015-3` (retire « titre dans l'organe de la décision » ; `cwe = "CWE-863"`).
  - `M-SEC-016-1` (une seconde voix différente remplace la première ; `cwe = "CWE-863"`).
  - `M-FR-E10-2` (garde I-7 retirée de la proposition : `admettre_membre` d'une personne déjà membre admis), `M-FR-E10-3` (garde « organe d'administration seulement » retirée de la proposition de `ouvrir_mandat`).
  - Ajoutés au rouge (2026-12-28) : `M-FR-E10-4` (portée exigée par `ProposerDecision` remplacée par `entite:voter` ; `cwe = "CWE-285"`), `M-SEC-015-4` (objet jugé avant le titre ; `cwe = "CWE-209"`). `M-SEC-014-3` protège `FR-E11` : SEC-014 a déjà ses cinq mutants (PO, 2026-12-29).
  - Ajoutés au rouge (2026-12-29) : `M-SEC-015-5` (identifiants confondus jugés avant le titre ; `cwe = "CWE-209"`), `M-FR-E11-2` (voter en constitution dit la décision inconnue ; `cwe = "CWE-209"`), `M-R-14-1` (`decision_id` égal à `entite_id` admis), `M-R-14-2` (`qualite_id` ou `mandat_id` égal à `entite_id` admis).
- **Couches** : domaine (`DecisionOrgane`, `Objet`, `Voix`, `Titre`, lignes `ProposerDecision` et `Voter`, résolution du titre I-9 sans la garde « titre ouvert », gardes de la proposition R-14, R-15, R-17 à R-19) → cas d'usage (portées `entite:proposer`, `entite:voter` ; organe concerné pour le plafond) → adaptateurs (aiguillage des deux types) → contrat (relu).
- **Gates** : `unit`, `mutants`, `lint`, `verify`, `contrat`.
- **Dépendances** : E1.1 (titres ouverts par la constitution : qualités des fondateurs, mandats initiaux).
- **Points d'arrêt** : aucun prévu.
- **Estimation** : **L** (1 j) · **6 tours** *(v0.1 : L · 5 ; + gardes de la proposition, portée par acte, SEC-015 pour proposer ; − le titre clos)*.

### Story E3.2 — Constater le résultat et clore, sans calcul ; le silence ne tranche rien
- **En tant que** personne qui a voix dans l'organe, **je veux** constater le résultat d'une
  décision **afin qu'**elle soit close sous mon titre, sans que l'OS compte les voix à ma place.
- **Exigences couvertes** : FR-E12, FR-E13, FR-E03 (l'organe désigné ne tranche rien) ; NFR-E01,
  NFR-E04, NFR-E09 ; SEC-014, SEC-015, SEC-016, SEC-010 (étendu) ; I-6, I-9, I-11, I-12 ; Q5, QP5 ; S1, S6 ;
  table des refus R-2, R-4, R-10, R-13, R-20.
- **Critères (Gherkin)** :
  - `Étant donné une décision proposee qui a reçu deux voix pour, quand une personne qui a voix dans l'organe constate adoptee, alors ResultatConstate porte le résultat et le titre de qui constate, la décision passe close, et la chaîne de l'entité vérifie intacte.`
  - `Étant donné une voix pour et une voix contre, quand un titulaire constate sans_suite, alors la décision se clôt sur ce résultat ; aucune règle ne tranche le partage.`
  - `Étant donné une décision proposee sans voix ni constat, quel que soit le nombre de commandes traitées ensuite, alors elle reste proposee : aucune échéance, aucun abonné, aucun organe désigné ne la tranche.`
  - `Étant donné une décision close, alors toute voix ou tout second constat est refusé ; une correction est une nouvelle décision dont corrige cite la première, qui reste inchangée.`
- **Classes de tests** :
  - `@happy` — deux voix pour, constat `adoptee`, décision close, chaîne intacte (flux 2) ; partage un contre un clos `sans_suite` (flux 6).
  - `@negative` — constat sans titre dans l'organe → `sans_titre` (R-10) ; voix ou second constat sur une décision close → `objet_clos` (R-20) ; décision inconnue → `objet_inconnu` (R-13).
  - `@edge` — constat sans aucune voix exprimée, accepté ; **constat `adoptee` avec une voix pour sur deux titulaires, accepté** (asbl-quorum, asbl-majorites non codées) ; deux constats concurrents : un gagne, l'autre `conflit_de_version` puis `objet_clos` ; correction par une nouvelle décision citant la première.
  - `@security` — SEC-014 : jetons `Agent` et `Service` porteurs de `entite:constater` refusés → `acteur_non_humain` (flux 3, avec la proposition et la voix de E3.1) ; jeton porteur de `entite:voter` seul sur `ConstaterResultat` → `hors_portee` (C-4) ; SEC-015 : **constater sous le titre d'une autre personne** → `sans_titre` (C-4) ; SEC-016 : voix après clôture refusée (flux 4, avec la voix sans titre et la voix en double) ; SEC-010 étendu : un test affirme qu'aucun abonné du processus ne produit de commande ni de `ResultatConstate`, que seule `ConstaterResultat` produit `ResultatConstate` dans la table commande → fait (ce qui tue `M-SEC-010-3`), et qu'aucun fait de résultat ne vient d'une nature autre que `Personne`.
- **Mutants déclarés** :
  - `M-FR-E12-1` (`Agent` ajouté à la ligne `ConstaterResultat` ; `cwe = "CWE-862"`).
  - `M-SEC-016-2` (voix acceptée en situation `close` ; `cwe = "CWE-863"`), `M-SEC-016-3` (second constat accepté ; `cwe = "CWE-362"`).
  - `M-FR-E13-1` (introduit une comparaison du résultat aux voix, `adoptee` refusé sans majorité des voix exprimées ; tué par le test qui croise tous les suffrages et les trois résultats : aucune voix, partage, voix contraires ; « une voix pour sur deux titulaires » seul ne le tue pas, une sur une exprimée étant une majorité ; preuve d'absence de règle, RP1).
  - `M-SEC-010-3` (dans la table commande → fait d'`entite-application`, `Voter` produit `ResultatConstate` au lieu de `VoixExprimee` ; tué par `entite-application::aucun_fait_de_resultat_sans_constat_humain`, le test du `@security` SEC-010 étendu ; `cwe = "CWE-284"` ; le catalogue tient déjà `M-SEC-010-1` et `-2`, F-4).
  - Ajoutés au vert (2026-12-29, relecture du gardien de tags) : `M-FR-E12-2` (`entite:voter` acceptée pour constater ; `cwe = "CWE-285"`), `M-FR-E12-3` (clôture jugée avant le titre au constat ; `cwe = "CWE-209"`). Ils protègent `FR-E12` : SEC-014 a ses cinq mutants, SEC-015 en a quatre et garde sa dernière place à `M-SEC-015-2` (E2.1).
  - Ajouté au bleu (2026-12-29, gardien de tags) : `M-FR-E11-3` (clôture jugée avant le titre à la voix ; protège `FR-E11` ; `cwe = "CWE-209"`).
- **Couches** : domaine (ligne `ConstaterResultat`, gardes I-11 et I-12, `corrige`) → cas d'usage (portée `entite:constater`) → adaptateurs (aiguillage) → contrat (relu) → doc vivante.
- **Gates** : `unit`, `mutants`, `doc-vivante` (flux 2, 3, 4, 6), `lint`, `verify`.
- **Dépendances** : E3.1.
- **Points d'arrêt** : aucun prévu.
- **Estimation** : **M** (0,75 j) · **4 tours** *(v0.1 : M · 3 ; + portée par acte, SEC-015 pour constater, `M-SEC-010-3`)*.

## Épopée E2 — Membres et mandats · Must

### Story E2.1 — Enregistrer une décision adoptée : admettre, retirer, ouvrir et clore un mandat
- **En tant que** personne qui a voix dans l'organe qui a décidé, **je veux** enregistrer
  l'exécution d'une décision adoptée **afin que** la composition de l'entité et ses mandats soient
  tracés, datés et rattachés à la décision qui les fonde.
- **Exigences couvertes** : FR-E04, FR-E05, FR-E06, FR-E07 ; NFR-E01, NFR-E04 ; SEC-014, SEC-015,
  SEC-018 ; I-7, I-8, I-9, I-13, I-15 ; QP2, QP3, QA-2 ; table des refus R-2, R-4, R-8, R-11 à R-19,
  R-22, R-23 ; C-5 (titre clos, `M-SEC-015-2`).
- **Critères (Gherkin)** :
  - `Étant donné une décision de l'entité close au résultat adoptee, d'objet admettre_membre (personne P, qualité q), quand une personne qui a voix dans l'organe qui a décidé enregistre AdmettreMembre (P, q) en la citant, alors MembreAdmis ouvre la qualité q de P et cite la décision, qui est désormais exécutée.`
  - `Étant donné un enregistrement dont un champ diffère de l'objet décidé, alors cible_differente et rien n'est écrit ; étant donné une décision non close, rejetee, sans_suite ou déjà exécutée, alors decision_non_adoptee.`
  - `De même pour RetirerMembre, OuvrirMandat (organe d'administration seulement) et CloreMandat ; la compétence de l'organe qui a décidé n'est pas jugée.`
  - `Étant donné une décision adoptee d'objet admettre_membre (P) et P admis entre-temps par une autre décision exécutée, quand on enregistre la première, alors titre_deja_ouvert, rien n'est écrit, et la décision reste close, adoptee et non exécutée (règle d'acte de la table des refus).`
  - `Étant donné une qualité close par MembreRetire ou un mandat clos par MandatClos, alors proposer, voter ou constater sous ce titre est refusé sans_titre (C-5).`
- **Classes de tests** :
  - `@happy` — admettre, retirer, ouvrir, clore, chacun citant sa décision adoptée ; historique relu, chaîne intacte.
  - `@negative` — décision inconnue → `objet_inconnu` (R-13) ; non close, rejetée, sans suite, déjà exécutée → `decision_non_adoptee` (R-22) ; d'un autre objet → `cible_differente` (R-23) ; à l'enregistrement : personne déjà membre → `titre_deja_ouvert` (R-17, I-7) ; mandat déjà ouvert pour cette personne dans cet organe → `titre_deja_ouvert` (R-18, I-8) ; mandat dans l'assemblée générale → `organe_inadmis` (R-19, I-8, QP3) ; qualité ou mandat inconnus → `objet_inconnu` (R-15) ; `qualite_id` ou `mandat_id` pris par une autre décision exécutée entre la proposition et l'enregistrement → `conflit_de_version` (R-14) ; qualité déjà close, mandat déjà clos → `objet_clos` (R-16) ; à la proposition (`ProposerDecision`, garde ajoutée ici) : `retirer_membre` d'une qualité close, `clore_mandat` d'un mandat clos → `objet_clos` (R-16).
  - `@edge` — **retrait du dernier membre accepté** ; **ouverture d'un seul mandat dans un organe d'administration vide, acceptée** (asbl-deux-administrateurs non codée) ; clôture du dernier mandat acceptée, une décision en cours de cet organe reste `proposee` ; le retrait ne clôt aucun mandat (I-15) ; personne retirée puis réadmise : deux qualités distinctes ; enregistrement rejoué 100 fois en concurrence, un fait ; deux enregistrements concurrents de la même décision : un seul (une exécution) ; voix concurrente à la clôture du mandat : jugée avant ou après, jamais entre ; voix après la clôture du mandat → `sans_titre`.
  - `@security` — SEC-014 : jeton `Agent` porteur de `entite:enregistrer` refusé sur les quatre commandes → `acteur_non_humain` ; jeton porteur d'une autre portée `entite:*` seulement (`entite:voter`) → `hors_portee` sur les quatre (C-4) ; SEC-018 : une décision d'une autre entité ne peut pas être citée (`objet_inconnu`, R-23) ; double exécution refusée ; SEC-015 (QA-2) : enregistrant sans voix dans l'organe qui a décidé, ou sous le titre d'une autre personne → `sans_titre` (R-12) ; **SEC-015, titre clos (déplacé de E3.1, C-5)** : proposer, voter ou constater sous une qualité close par `MembreRetire` ou un mandat clos par `MandatClos` → `sans_titre` (R-11) ; une clôture de mandat ne réécrit aucune voix exprimée ; aucun montant n'est exprimable (asbl-mandat-gratuit non codée).
- **Mutants déclarés** :
  - `M-FR-E04-1`, `M-FR-E05-1`, `M-FR-E06-1`, `M-FR-E07-1` (`Agent` ajouté à la ligne de chaque acte ; `cwe = "CWE-862"`).
  - `M-SEC-018-1` (garde « même entité » retirée), `M-SEC-018-2` (« close » retirée), `M-SEC-018-3` (« `adoptee` » retirée), `M-SEC-018-4` (« objet identique champ à champ » retirée), `M-SEC-018-5` (« une seule exécution » retirée) ; `cwe = "CWE-863"` pour 1 à 3 et 5, `cwe = "CWE-345"` pour 4.
  - `M-FR-E04-2` (une seconde qualité ouverte admise pour la même personne à l'enregistrement, I-7), `M-FR-E06-2` (mandat admis dans l'assemblée générale à l'enregistrement, I-8).
  - `M-SEC-015-2` (retire la garde « titre ouvert » de la résolution du titre ; tué par le `@security` « voter sous un mandat clos » ; `cwe = "CWE-863"` ; **déplacé de E3.1**, C-5).
  - Mutants d'absence (F-7, RP1) : `M-FR-E05-2` (introduit un minimum : le retrait du dernier membre est refusé ; tué par le `@edge` « retrait du dernier membre accepté »), `M-FR-E06-3` (introduit un minimum : l'ouverture d'un mandat dans un organe d'administration sans autre mandat ouvert est refusée ; tué par le `@edge` « un seul mandat dans un organe vide, accepté »).
- **Couches** : domaine (`QualiteDeMembre`, `Mandat`, quatre lignes, garde I-13 commune, I-7, I-8, I-15 à l'enregistrement ; garde « titre ouvert » ajoutée à la résolution du titre ; garde `objet_clos` ajoutée à la proposition) → cas d'usage (portée `entite:enregistrer`, organe concerné = celui de la décision citée) → adaptateurs (aiguillage des quatre types) → contrat (relu).
- **Gates** : `unit`, `mutants`, `lint`, `verify`.
- **Dépendances** : E3.2 (une décision close et adoptée).
- **Points d'arrêt** : aucun prévu.
- **Estimation** : **L** (1 j) · **6 tours** *(v0.1 : L · 5 ; + titre clos et `M-SEC-015-2` venus de E3.1, gardes d'état à l'enregistrement, deux mutants d'absence)*.

## Épopée E4 — Durcir sans affaiblir · Should

### Story E4.1 — Plafond de la chaîne, durcir le plafond d'un organe, jamais l'affaiblir
- **En tant que** personne qui a voix dans un organe, **je veux** fixer pour cet organe, par une
  décision adoptée, un plafond plus strict que celui de l'entité **afin qu'**une fille durcisse la
  règle de son parent sans jamais l'affaiblir.
- **Exigences couvertes** : FR-E20, FR-E21 ; NFR-E01, NFR-E04, NFR-E11 ; SEC-014, SEC-017, SEC-018 ; I-13,
  I-14 ; Q6, QA-4 ; S4 ; table des refus R-2, R-3, R-4, R-12, R-15, R-22 à R-24.
- **Critères (Gherkin)** :
  - `Étant donné une entité au plafond 3 et une décision adoptee d'objet durcir_plafond (organe d'administration, 2), quand elle est enregistrée, alors PlafondDurci est écrit, et le plafond effectif d'une commande de cet organe est le plus strict du rôle, de l'entité et de l'organe.`
  - `Étant donné un plafond demandé plus lâche que celui de l'entité, ou que le plafond courant de l'organe, ou sous le niveau requis par les commandes de l'organe, alors plafond_affaibli et rien n'est écrit, à la proposition (ProposerDecision d'objet durcir_plafond) comme à l'enregistrement (DurcirPlafond) (R-24).`
  - `Le plafond de l'associé et du déploiement reste la constante Niveau(3).`
- **Classes de tests** :
  - `@happy` — organe durci ; commande de niveau suffisant acceptée sous le plafond de la chaîne.
  - `@negative` — plafond plus lâche que celui de l'entité → `plafond_affaibli`, à la proposition et à l'enregistrement (R-24) ; commande d'un niveau insuffisant pour le plafond effectif → `niveau_insuffisant` (R-3) ; organe inconnu de l'entité → `objet_inconnu` (R-15) ; décision non adoptée → `decision_non_adoptee` (R-22).
  - `@edge` — plafond égal à celui de l'entité accepté ; durci à 2 puis demande de retour à 3 → `plafond_affaibli` (QA-4 : pas de remontée) ; plafond de l'entité égal à celui du rôle ; organe sans plafond propre = celui de l'entité ; propriété (`proptest`) : `plafond_de_chaine` n'excède aucun maillon et égale l'un d'eux.
  - `@security` — SEC-017 : le plafond de contrôle est relu de l'agrégat replié, jamais de la charge ni de l'enveloppe ; borne basse tenue (l'organe ne se verrouille pas) ; SEC-014 : jeton `Agent` refusé → `acteur_non_humain` ; jeton porteur d'une autre portée `entite:*` seulement (`entite:constater`) → `hors_portee` (C-4) ; SEC-015 : enregistrant sous le titre d'une autre personne → `sans_titre` (R-12) ; non-régression : plafonds de l'associé et du déploiement inchangés.
- **Mutants déclarés** :
  - `M-SEC-017-1` (comparaison « plafond demandé ≤ plafond de l'entité » inversée ; `cwe = "CWE-284"`), `M-SEC-017-2` (borne basse retirée ; `cwe = "CWE-284"`), `M-SEC-017-3` (plafond de l'entité pris de la charge au lieu de l'agrégat ; `cwe = "CWE-863"`).
  - `M-FR-E20-1` (`plafond_de_chaine` prend le plus lâche des maillons).
  - `M-FR-E21-1` (`Agent` ajouté à la ligne `DurcirPlafond` ; `cwe = "CWE-862"`).
- **Couches** : domaine (`plafond_de_chaine` pur, ligne `DurcirPlafond`, garde I-14 à l'enregistrement et à la proposition d'objet `durcir_plafond`, garde I-13 réutilisée) → cas d'usage (repli avant la revérification du niveau, `Plafonds.entite = min(entité, organe)`) → adaptateurs (aiguillage) → contrat (relu) → doc vivante.
- **Gates** : `unit`, `mutants`, `doc-vivante` (flux 5), `lint`, `verify`.
- **Dépendances** : E2.1 (garde I-13 commune).
- **Points d'arrêt** : aucun prévu ; le noyau ne change pas (ADR-022 § 3). Un changement de `Plafonds` du noyau serait hors architecture : arrêt.
- **Estimation** : **M** (0,75 j) · **3 tours**.

## Épopée E5 — Lire, prouver, livrer · Must

### Story E5.1 — Vue de l'entité en lecture seule, reconstruite au redémarrage ; vérification de sa chaîne
- **En tant que** associé ou cockpit, **je veux** lire l'entité et ses décisions et rejouer sa
  chaîne **afin de** voir la structure sans pouvoir la modifier, et savoir si son histoire a été
  touchée.
- **Exigences couvertes** : FR-E30, FR-E31 ; NFR-E03, NFR-E12 (aucune migration) ; SEC-012,
  SEC-020 ; architecture § 5 (proposition au cockpit) ; projection des faits de FR-E01 à FR-E07, FR-E10 à
  FR-E12 et FR-E21 (C-6).
- **Critères (Gherkin)** :
  - `Étant donné une entité constituée avec une décision close, quand je lis GET /v1/entites/{entite_id} et GET /v1/entites/{entite_id}/decisions/{decision_id}, alors les réponses suivent les schémas Entite et DecisionOrgane de 0.5.0, sans acteur d'enveloppe, sans jti, sans charge brute, et joignent l'état de la chaîne vérifiée à la lecture.`
  - `Étant donné chacun des onze faits du flux entite.entite, quand VueEntites l'applique, alors la vue change comme suit, et seulement ainsi : ConstitutionProposee → situation en_constitution, forme courante et version 1, plafond, fondateurs (consenti faux), organes et organe désigné ; ConstitutionConsentie → consenti vrai, et au dernier consentement situation constituee, qualités des fondateurs et mandats initiaux ouverts ; MembreAdmis → qualité ouverte (ouverte_le) ; MembreRetire → close_le ; MandatOuvert → mandat ouvert (ouvert_le) ; MandatClos → clos_le ; FormeReecrite → nouvelle version courante, l'ancienne gardée dans versions ; PlafondDurci → plafond de l'organe ; DecisionProposee → décision proposee (objet, corrige) ; VoixExprimee → voix (titre, valeur, version) ; ResultatConstate → constat et état close ; et tout enregistrement → executee_a de la décision citée. (C-6 : la projection de ces faits a un propriétaire, cette story.)`
  - `Étant donné le binaire redémarré sur la même base PostgreSQL, alors la vue de l'entité est reconstruite à l'identique depuis l'audit.`
  - `Étant donné les faits d'une entité, quand je lis GET /v1/audit/entite.entite/{entite_id}/verification, alors intacte avec le nombre d'entrées ; après la retouche en base d'un champ couvert, rompue avec la version et la raison.`
- **Classes de tests** :
  - `@happy` — entité avec ses deux organes, ses membres, ses mandats, une décision avec voix et constat ; chaîne intacte ; un test par fait des onze, qui applique le fait et compare la vue attendue champ à champ (C-6).
  - `@negative` — écriture sur une route de lecture refusée ; entité ou décision inconnue, ou identifiant hors forme → 404 ; chaque champ couvert retouché, une entrée supprimée ou insérée → rompue, avec sa raison (flux 7).
  - `@edge` — `organes[].plafond` porte la valeur effective : celle de l'entité tant que l'organe n'est pas durci, la sienne ensuite (décision du PO du 2026-12-22 ; le contrat ne peut pas le prouver) ; entité sans décision ; flux réduit à la proposition de constitution ; chaîne rompue affichée comme telle ; liste à sa borne `maxItems`.
  - `@security` — SEC-020 : ni acteur, ni `jti`, ni charge dans les réponses (test par schéma et par recherche de valeurs semées) ; SEC-012 : un fait forgé ou non signé est refusé par `VueEntites` et compté ; entrée re-signée par une clé inconnue → `cle_inconnue` ; une nature `Agent` lit sans pouvoir agir ; la vue n'a aucune poignée sur le bus de commandes (typage).
- **Mutants déclarés** : `M-SEC-012-2` (`VueEntites` applique un fait sans vérifier sa signature ; `cwe = "CWE-345"`), `M-SEC-020-2` (la lecture expose l'acteur de l'enveloppe ; `cwe = "CWE-200"`). `M-FR-E30-1` est avancé en E1.1 (TE-E07).
- **Livrable joint** : `docs/propositions/cockpit-lecture-entite.md`, proposition de lecture des deux routes par le cockpit, adressée à l'humain ; aucun fichier de Foyer modifié par un agent ; aucun droit d'écriture demandé au cockpit.
- **Couches** : cas d'usage (`VueEntites`, `rejouer`, `LectureEntites`) → adaptateurs (port `LectureEntite` branché sur les deux routes d'`associe-http`, déjà montées par E0.2, `PontLectureEntite` au binaire, flux `entite.entite` sur la route de vérification existante) → contrat (relu) → services (PostgreSQL éphémère).
- **Gates** : `unit`, `contrat`, `services` (`KZ_SERVICES=1`), `mutants`, `doc-vivante` (flux 7), `plancher` (aucune migration), `lint`, `verify`.
- **Dépendances** : E1.1, E3.2, **E2.1, E1.2 et E4.1** (C-6 : la vue projette `MembreAdmis`, `MembreRetire`, `MandatOuvert`, `MandatClos`, `FormeReecrite` et `PlafondDurci`, qui n'existent qu'après elles) ; vague 4.
- **Points d'arrêt** : aucun prévu. Si un index de lecture s'avérait nécessaire : migration additive avec sa descente, signalée au PO avant d'écrire ; non additive : arrêt (A-6).
- **Estimation** : **L** (1 j) · **5 tours** *(v0.1 : L · 4 ; + la projection explicite des onze faits, un test par fait)*.

### Story E5.2 — Livraison de l'OS d'entité dans la grappe, flux et journaux propres
- **En tant que** associé, **je veux** rejouer le cycle de l'entité contre l'OS livré **afin de**
  faire le test de vérité sur ma machine, sans fuite dans les journaux.
- **Exigences couvertes** : QP6 ; NFR-E02 (en grappe), NFR-E07, NFR-E08, NFR-E11, NFR-E13 (mesure) ;
  SEC-014 (royaume), SEC-020 ; OE8.
- **Critères (Gherkin)** :
  - `Étant donné le royaume de test dont le modèle accorde les cinq portées entite:* aux seules personnes fictives, quand je lance bash harness/livrer-local.sh, alors l'OS livré répond /pret 200 et harness/flux-os.py rejoue constitution, décision complète, refus d'un jeton d'agent et durcissement puis affaiblissement refusé.`
  - `Après ce parcours, harness/journaux-propres.sh ne trouve dans les journaux et les métriques ni secret, ni jeton émis, ni pseudonyme fictif semé, ni charge en écho.`
  - `Le chart, la plomberie (flux.yaml) et les secrets sont inchangés : le gate rendu juge à l'identique ; la latence au 95e centile d'une commande de l'entité et la mémoire sont mesurées et consignées au registre (mesure, pas gate).`
- **Classes de tests** :
  - `@happy` — livraison, flux de l'entité contre l'OS livré.
  - `@negative` — jeton d'une personne fictive sans portée `entite:*` → `hors_portee` ; jeton du client d'agent → refusé ; jeton signé par une clé étrangère au royaume (forgé par `harness/flux-os.py`, comme au flux 4 de la tranche) → `jeton_invalide` sur une commande d'entité (R-1) ; la grappe n'importe qu'un royaume et le chart, la plomberie et les secrets restent inchangés : l'autre royaume reste prouvé par les tests de `kongruenz-keycloak` (`algorithmes_refuses_et_autre_royaume`, `jeton_d_un_autre_royaume_refuse`, gate `services`), F-8.
  - `@edge` — rejeu de la livraison (le pod roule) : la vue de l'entité est reconstruite depuis l'audit, identique ; vérification de chaîne intacte après rejeu.
  - `@security` — aucune portée `entite:*` accordée au client d'agent ni de service dans le modèle du royaume (`harness/autotest-royaume.py`, nouveau, appelé par `harness/autotest.sh` : une ligne « ✓ » par client jugé, rouge si un client d'agent ou de service porte une portée `entite:*`, ou si une personne fictive n'a pas les cinq) ; journaux propres (SEC-020, NFR-E08) ; gate `plancher` vert (NFR-E07, image analysée) ; aucun flux réseau ni secret nouveau.
- **Mutants déclarés** : `M-SEC-014-2` (le modèle du royaume `harness/keycloak/royaume.json.modele` accorde `entite:voter` au client d'agent ; tué par `script:harness/autotest-royaume.py` ; `cwe = "CWE-862"`, F-1), `M-SEC-020-3` (`entite-http` journalise la charge d'une commande d'entité refusée ; tué par `entite-http::refus_journalise_sans_charge` seul, le test de journal de l'adaptateur qui sème une valeur marquée dans la charge et la cherche dans le journal capturé ; `cwe = "CWE-532"`, F-2).
- **Couches** : IaC et harnais (`harness/keycloak/royaume.json.modele`, `harness/autotest-royaume.py`, `harness/flux-os.py`, `harness/livrer-local.sh`) ; adaptateur (`entite-http`, test de journal) ; aucun domaine, aucun contrat.
- **Gates** : `terrain` (`KONGRUENZ_TERRAIN=1`), `plancher`, `rendu`, `harnais`, `mutants`, puis `KZ_SERVICES=1 KONGRUENZ_TERRAIN=1 bash harness/ci.sh` complet (PRD § 17) ; verrou commun des gates lourds.
- **Dépendances** : toutes les autres stories (dernière de la release).
- **Points d'arrêt** : aucun prévu. Si la grappe livrée devait être détruite ou relevée, accord du PO d'abord (données fictives, comme le 2026-12-17). Mémoire : 2,5 Go libres exigés avant la levée.
- **Estimation** : **L** (1 j) · **5 tours**.

## Épopée E6 — Règles nommées · Should

### Story E6.1 — Liste versionnée des règles nommées, sans effet sur le code
- **En tant que** juriste lecteur ou agent de veille, **je veux** une liste des quinze règles de droit
  nommées, chacune avec son identifiant, sa source, son statut et sa version **afin de** savoir ce
  que l'OS appliquera un jour et que rien n'en est appliqué aujourd'hui.
- **Exigences couvertes** : FR-E40 ; NFR-E09 ; Q2, S6.
- **Critères (Gherkin)** :
  - `Étant donné docs/domaine/regles-nommees.md, alors il porte les quinze règles du brief § 10ter, chacune avec un identifiant unique, sa source, son statut et la version 1, et une procédure écrite de nouvelle version qui garde l'ancienne lisible.`
  - `Chaque règle porte, sur sa propre ligne, le marquage que relève le gate a-confirmer (aucune n'est adoptée avant le juriste, Q2) ; chaque marquage a sa ligne dans docs/pilotage/a-confirmer.md ; le gate a-confirmer est vert (F-6).`
  - `Étant donné harness/regles-nommees.py, joué par bash harness/run-a-confirmer.sh après son propre contrôle, alors il écrit une ligne « ✓ » par vérification et rougit si le fichier n'a pas quinze règles, si deux identifiants se répètent, si une règle n'a pas sa source, son statut ou sa version, ou si une règle ne porte pas le marquage (F-5, F-6).`
  - `Le fichier renvoie, pour chaque règle dont l'absence se prouve, au test @edge qui la prouve : un fondateur seul (E1.1), dernier membre retiré et un administrateur seul (E2.1), une voix sur deux (E3.2).`
- **Classes de tests** :
  - `@happy` — la liste se lit, quinze identifiants, tous uniques, chacun marqué (`harness/regles-nommees.py`, gate `a-confirmer`).
  - `@negative` — sur une copie (mini-dépôt de `harness/autotest.sh`, gate `harnais`) : une règle dont le marquage est retiré rougit `regles-nommees.py` ; une règle marquée sans ligne à l'inventaire rougit le gate `a-confirmer`.
  - `@edge` — une version 2 d'une règle, rédigée selon la procédure, garde la version 1 lisible.
  - `@security` — aucune commande ni aucun crate ne lit ce fichier (vérification de `regles-nommees.py` : son chemin cherché dans `crates/`, `modules/` et `apps/`, aucune occurrence) ; aucune portée d'écriture n'existe pour un agent de veille (lien avec E5.2).
- **Mutants déclarés** : aucun nouveau ; la règle est tenue par l'autotest du gate `a-confirmer` et de `regles-nommees.py` (harnais) et par les mutants d'absence `M-FR-E13-1` (E3.2), `M-FR-E05-2` et `M-FR-E06-3` (E2.1) des `@edge` cités.
- **Couches** : documentation du domaine (`docs/domaine/regles-nommees.md`) et inventaire (`docs/pilotage/a-confirmer.md`) ; un script du harnais (`harness/regles-nommees.py`, appelé par `harness/run-a-confirmer.sh`) et son autotest (`harness/autotest.sh`) ; aucun code du produit (F-5).
- **Gates** : `a-confirmer`, `unit`, `harnais`.
- **Dépendances** : E0.1 (peut avancer en parallèle de tout le reste ; les renvois aux tests `@edge` se complètent à mesure, au plus tard avant E5.2).
- **Points d'arrêt** : aucun prévu ; aucune règle n'est tranchée ni codée (elle attend un juriste, puis le PO).
- **Estimation** : **M** (0,75 j) · **3 tours** *(v0.1 : S · 2 ; + le script, son autotest et le marquage exigé)*.

## Stories transverses

- **Documentation vivante** : `docs/vivante/os-entite.feature`, sept flux du PRD § 9, chacun écrit
  par la story qui en fournit le test : flux 1 (E1.1), 2, 3, 4, 6 (E3.2), 5 (E4.1), 7 (E5.1).
- **Émergence** : réserve de 20 %, pour l'imprévu validé par le PO (par exemple un index de lecture,
  une borne du contrat à revoir avant E0.2, ou un défaut de la grappe à la livraison).
- **Scaling** : sans objet (Scrum à deux).
- **ITIL** : rien de neuf ; la livraison locale et la reconstruction de la tranche s'appliquent
  telles quelles (le gate `reconstruction` relit les faits de l'entité s'il y en a).

## Ordre proposé et vagues *(l'IA propose, le PO tranche au pilotage)*

| Vague | Stories | Pourquoi |
|---|---|---|
| 0 | E0.1 → E0.2 ; E6.1 en parallèle dès E0.1 | habilitant ; motif `protege` élargi avant tout mutant `M-FR-E*` (C-1) ; le contrat et les noms figés avant tout code du domaine (A-2, dérogation C-2) |
| 1 | E1.1 | premier fait de l'entité ; titres ouverts par la constitution (amorçage, RP3) |
| 2 | E3.1 → E3.2 | l'enregistrement cite une décision close et adoptée (QP2) : la décision précède les membres |
| 3 | E2.1, puis E1.2 et E4.1 en parallèle | E1.2 et E4.1 réutilisent la garde I-13 de E2.1 ; E2.1 apporte le premier titre clos (C-5) |
| 4 | E5.1 | la vue projette les faits de E2.1, E1.2 et E4.1 (C-6) |
| 5 | E5.2 | livraison et test de vérité, en dernier |

Chemin critique : E0.1, E0.2, E1.1, E3.1, E3.2, E2.1, E4.1 (ou E1.2), E5.1, E5.2, soit **9 stories
en série** (v0.1 : 8 ; E5.1 y entre par C-6). Les épopées du PRD gardent leur numéro ; l'ordre de
fabrication n'est pas celui des numéros (E3 avant E2, E1.2 après E2.1), et chaque story déclare ses
dépendances.

## Estimation chiffrée *(v0.2)*

| Couche dominante | Stories | Σ jours (horloge, supervision) | Σ tours (passes d'agent) |
|---|---|---|---|
| Domaine et cas d'usage | E1.1 (L·5), E1.2 (S·2), E2.1 (L·6), E3.1 (L·6), E3.2 (M·4), E4.1 (M·3) | 5,00 | 26 |
| Adaptateurs (lecture, services) | E5.1 (L·5) | 1,00 | 5 |
| Frontend | — (hors scope) | 0 | 0 |
| Contrat et CI | E0.1 (M·3), E0.2 (L·6) | 1,75 | 9 |
| IaC et livraison | E5.2 (L·5) | 1,00 | 5 |
| Documentation du domaine | E6.1 (M·3) | 0,75 | 3 |
| **Sous-total** | **11 stories** | **9,50** | **48** |
| Émergence 20 % | | 1,90 | 10 |
| **Total** | | **≈ 11,4 j** | **≈ 58 cycles** |

- **Écart à la v0.1** (9,0 j, 41 tours ; 10,8 j et 49 avec la réserve) : + 0,5 j et + 7 tours.
  E0.1 S·2 → M·3 (C-1) ; E0.2 5 → 6 tours (deux codes, script de non-rupture, C-3, C-7) ; E3.1
  5 → 6 (gardes de la proposition, portée par acte) ; E3.2 3 → 4 (C-4, F-4) ; E2.1 5 → 6 (C-5,
  F-7, gardes d'état) ; E5.1 4 → 5 (C-6) ; E6.1 S·2 → M·3 (F-5, F-6). Inchangées : E1.1, E1.2,
  E4.1, E5.2.
- **Coût superviseur** = Σ jours × taux du pair ÷ ratio de supervision (abaque § 1) : c'est le poste
  dominant ; il comprend la relecture des revues des gardiens et l'acceptation de chaque story.
- **Coût modèle** = Σ cycles × coût d'un cycle ; négligeable devant le précédent.
- **Comparaison au brief (§ 18)** : 6 à 10 stories et 25 à 45 cycles annoncés. Ce découpage donne
  11 stories (14 candidates du PRD regroupées), une de plus que la fourchette, et **48 cycles hors
  réserve, trois au-dessus** de la fourchette (41 en v0.1) ; 58 avec la réserve. Le dépassement vient
  des conditions du Validateur, qui ferment des cas qu'un agent aurait dû deviner : il se paie en
  tours, pas en stories. Le brief comptait 2 à 4 jours de relecture et d'arbitrage ; les jours
  d'horloge ci-dessus ne s'y comparent pas directement (ce sont des jours par story, pas de la
  seule relecture) : le pilotage convertit l'un en l'autre. Seed : la tranche (27 stories,
  ≈ 26 j, ≈ 115 cycles) ; l'OS d'entité réutilise noyau, contrat, audit, jetons et harnais.

## Matrice de traçabilité exigence → story *(v0.2)*

| Exigence | Stories | Exigence | Stories |
|---|---|---|---|
| FR-E01 | E1.1 (projection : E5.1) | NFR-E01 | E1.1, E1.2, E2.1, E3.1, E3.2, E4.1 |
| FR-E02 | E1.2 (identité opaque : E1.1 ; projection : E5.1) | NFR-E02 | E1.1 (renvoi au vérificateur de la tranche pour l'autre royaume), E5.2 |
| FR-E03 | E1.1, E3.2 | NFR-E03 | E1.1, E5.1 |
| FR-E04 | E2.1 (garde à la proposition : E3.1 ; projection : E5.1) | NFR-E04 | E1.1, E1.2, E2.1, E3.1, E3.2, E4.1 |
| FR-E05 | E2.1 (projection : E5.1) | NFR-E05 | E0.2 (`harness/contrat-non-rupture.py`) |
| FR-E06 | E2.1 (garde à la proposition : E3.1 ; projection : E5.1) | NFR-E06 | E0.2 |
| FR-E07 | E2.1 (projection : E5.1) | NFR-E07 | E0.2, E5.2 |
| FR-E10 | E3.1 (projection : E5.1) | NFR-E08 | E5.2 |
| FR-E11 | E3.1 (projection : E5.1) | NFR-E09 | E3.2, E6.1 |
| FR-E12 | E3.2 (projection : E5.1) | NFR-E10 | E0.1 (puis `verify` à chaque story) |
| FR-E13 | E3.2 | NFR-E11 | E0.2, E4.1, E5.2 (puis `ci.sh` à chaque story) |
| FR-E20 | E4.1 (porteur : E1.1) | NFR-E12 | E5.1 (aucune migration ; `plancher` à chaque story) |
| FR-E21 | E4.1 (projection : E5.1) | NFR-E13 | E5.2 (mesure) |
| FR-E30 | E5.1 | SEC-014 | E1.1, E1.2, E2.1, E3.1, E3.2, E4.1, E5.2 ; portée par acte (`hors_portee`) dans les six stories d'acte |
| FR-E31 | E5.1 | SEC-015 | E3.1 (voter, proposer), E3.2 (constater), E2.1 (enregistrer ; titre clos), E1.2, E4.1 (enregistrer) |
| FR-E40 | E6.1 | SEC-016 | E3.1, E3.2 |
| | | SEC-017 | E4.1 |
| | | SEC-018 | E2.1, E1.2, E4.1 |
| | | SEC-019 | E0.2, E1.1 |
| | | SEC-020 | E0.2, E5.1, E5.2 |
| | | SEC-021 | E0.2, E1.1 |
| | | SEC-010 (étendu), SEC-012 | E3.2 ; E5.1 |
| | | Règle du harnais `R-mutants-protege` (C-1) | E0.1 |

**Couverture** : 16 FR sur 16, 13 NFR sur 13, 8 SEC sur 8 (SEC-014 à SEC-021), plus SEC-010 et
SEC-012 prolongés ; chaque exigence couverte au moins une fois.

**Mutants par clé `protege`** (plafond de cinq, catalogue existant compris) : FR-E01 5 · FR-E02 3 ·
FR-E04 2 · FR-E05 2 · FR-E06 3 · FR-E07 1 · FR-E10 3 · FR-E11 1 · FR-E12 1 · FR-E13 1 · FR-E20 1 ·
FR-E21 1 · FR-E30 1 · NFR-E05 5 · SEC-010 3 (dont 2 existants) · SEC-012 2 (dont 1 existant) ·
SEC-014 3 · SEC-015 3 · SEC-016 3 · SEC-017 3 · SEC-018 5 · SEC-019 1 · SEC-020 3 · SEC-021 3 ·
ADR-022 1 · R-mutants-protege 1. Soit 58 mutants nouveaux (119 au catalogue aujourd'hui, 177
attendus en fin de release).

**Invariants de l'architecture (§ 2.3) → story** : I-1 E1.1 (puis chaque acte) · I-2 E1.1, E1.2 ·
I-3, I-4, I-5 E1.1 · I-6 E1.1, E3.2 · I-7, I-8 E3.1 (à la proposition), E2.1 (à l'enregistrement) ·
I-9 E3.1 (repris par E3.2, E2.1 ; « titre ouvert » : E2.1) · I-10 E3.1 · I-11, I-12 E3.2 · I-13
E2.1 (repris par E1.2, E4.1) · I-14 E4.1 · I-15 E2.1 · I-16 E0.2, E1.1.

**Flux de doc vivante (PRD § 9) → story** : 1 E1.1 · 2, 3, 4, 6 E3.2 · 5 E4.1 · 7 E5.1.

## Questions pour le PO

Seulement ce que les livrables validés ne tranchent pas. Option recommandée en premier.

| # | Question | Option recommandée | Alternative |
|---|---|---|---|
| QS-1 *(tranchée par le PO le 2026-12-20 : option recommandée, 16, 16, 200, et 200 versions de forme)* | Les bornes de taille entrent dans le contrat 0.5.0 et deviennent irréversibles à l'acceptation de E0.2 (le test de non-rupture rougit sur tout changement de borne). L'architecture les écrit `[hypothèse à valider : valeur]` : 1 à 16 fondateurs, 0 à 16 administrateurs initiaux, 200 par liste de la vue ; elle ne chiffre pas la borne des versions de forme. | **Retenir les valeurs de l'architecture (16, 16, 200) et 200 pour les versions de forme**, comme les autres listes de la vue | d'autres valeurs fixées par le PO avant E0.2 |
| QS-2 *(tranchée par le PO le 2026-12-20 : option recommandée, aux deux actes)* | Une garde d'état (I-7, I-8, qualité ou mandat clos, plafond affaibli) est-elle jugée à la proposition, à l'enregistrement, ou aux deux ? L'architecture ne le dit pas (C-3) | **Aux deux** (table des refus, « règle d'acte ») : aucune décision qu'on sait déjà inexécutable n'est mise aux voix, et l'état est rejugé à l'exécution ; une décision adoptée devenue inexécutable reste adoptée et non exécutée | à l'enregistrement seulement : on peut proposer et adopter une décision inexécutable (par exemple réadmettre une personne avant que son retrait soit enregistré), refusée à l'exécution |

Les deux codes ajoutés par la v0.2 (`titre_deja_ouvert`, `organe_inadmis`) le sont au titre de la
consigne du PO du 2026-12-20 (« tout code manquant entre dans la liste des codes de 0.5.0, ajout
seul ») ; ils se figent avec les autres noms à l'acceptation de E0.2 (A-2).

Le niveau requis des portées `entite:*` (`Niveau(1)`, architecture § 3) reste une hypothèse de
l'architecture ; le relever est un changement de politique réversible : la fabrication l'applique
tel quel, sans question.

---

*Dérivé du Manifeste Maury (CC BY-SA 4.0). Source : [`github.com/gilmry/manifest`](https://github.com/gilmry/manifest).*
