---
livrable: epics-stories
projet: Kongruenz, OS d'entité (l'entité et ses organes), au-dessus de l'OS d'associé
persona: 04-scrum-master (BMAD, TOGAF phase E)
version: 0.1
date: 2026-12-20
redige_par: agent (rôle conception-bmad, persona 04-scrum-master)
entree:
  - docs/conception/os-entite/01-product-brief.md v0.2 (validé par le PO le 2026-12-20, Q1 à Q10)
  - docs/conception/os-entite/02-prd.md v0.2 (validé par le PO le 2026-12-20, QP1 à QP6)
  - docs/conception/os-entite/03-architecture.md v0.2 (validée par le PO le 2026-12-20, QA-1 à QA-5 ; A-2, A-3, A-5)
  - docs/adr/ADR-022-os-entite-un-agregat-en-event-sourcing.md (accepté le 2026-12-20)
archetype: stateful api-first (inchangé ; Frontend hors scope ; harnais de contrat déjà en place, étendu par E0.2)
porte: release « OS d'entité », phase A
signature_humaine:
  nom: —
  role: PO
  date: —
statut: PROPOSÉ, attend le Validateur (persona 05) puis la validation du PO
---

# Épopées et stories : l'OS d'entité de Kongruenz (v0.1)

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
- **Idempotence** (NFR-E04) : pour chaque commande, un test `@edge` rejoue le même message 100 fois
  en concurrence (magasin en mémoire) et constate un fait, une entrée d'audit.
- **Codes de refus** : ceux du contrat 0.5.0 écrits par E0.2 (existants d'abord, puis `sans_titre`,
  `voix_deja_exprimee`, `decision_non_adoptee`, `plafond_affaibli`), sans écho de la charge.
- **Points d'arrêt** : aucun n'est prévu par l'architecture (§ 14 : A-4, A-6). Toute story s'arrête
  et remonte au registre (« 🔴 En attente », deux options) si : le test de non-rupture contre 0.4.0
  rougit ; une migration apparaît (même additive, elle se signale ; non additive, arrêt) ; une
  dépendance hors `ADR-016` est nécessaire ; une règle de droit semble requise ; un nom de type ou
  de flux doit changer après E0.2 (A-2).
- **Données** : personnes fictives en identifiants opaques, entité fictive (A-5, NFR-E07) ; aucun
  nom de personne nulle part.

## Épopée E0 — Le module d'entité existe et est jugé · Must *(Sprint 0 de la release, habilitant)*

### Story E0.1 — Squelette du module d'entité, lié au binaire, règle V5 élargie
- **En tant que** associé ou agent, **je veux** trois crates vides du module d'entité jugés par les
  gates et liés au binaire **afin que** chaque story suivante boucle dès son premier tour.
- **Exigences couvertes** : NFR-E10 ; ADR-022 § 4 (A-3) ; QP6.
- **Critères (Gherkin)** :
  - `Étant donné les crates modules/entite/entite-domain, entite-application et entite-http, quand je lance bash harness/verify.sh, bash harness/run-lint.sh et bash harness/run-tests.sh, alors les trois sont formatés, sans avertissement, testés, et le code de sortie est 0.`
  - `Étant donné kongruenz-monolith qui lie les trois crates, quand verify juge la règle V5, alors elle est verte, et son libellé comme celui d'AGENTS.md nomment exactement entite-domain, entite-application et entite-http en plus de la liste de la tranche.`
  - `Étant donné entite-domain, alors il ne dépend que de kongruenz-kernel et de thiserror (V2).`
- **Classes de tests** :
  - `@happy` — dépôt avec le squelette : `verify`, `lint`, `unit` verts ; le binaire construit et démarre, `/sante` inchangé.
  - `@negative` — une dépendance d'infrastructure ajoutée à `entite-domain` → V2 rouge ; une dépendance de `entite-domain` vers `associe-*` ou `deploiement-*` → rouge (les OS ne dépendent pas l'un de l'autre).
  - `@edge` — un quatrième crate `entite-postgres` lié au binaire → V5 rouge (A-3 : rien d'autre) ; squelette sans aucune route d'entité : `POST /v1/commandes` refuse un type inconnu comme avant.
  - `@security` — le binaire ne lie aucun crate hors de la liste V5 (autotest de la tranche) ; aucun lien hors du dépôt (V6).
- **Mutants déclarés** : `M-ADR-022-1` (ajoute un quatrième crate `entite-*` à la liste V5 de `harness/verify.sh` ; tué par `script:harness/autotest-tranche.sh`).
- **Couches** : CI (harnais, `verify.sh`, `AGENTS.md`) → assemblage (`apps/kongruenz-monolith/Cargo.toml`). Aucun domaine.
- **Gates** : `verify`, `lint`, `unit`, `harnais`, `mutants`.
- **Dépendances** : aucune (première story de la release).
- **Points d'arrêt** : aucun prévu (V5 décidée par le PO, A-3).
- **Estimation** : **S** (0,5 j de supervision) · **2 tours**.

### Story E0.2 — Contrat 0.5.0 en ajout seul, noms figés (A-2), test de non-rupture
- **En tant que** cockpit ou consommateur du contrat, **je veux** les types de l'entité écrits
  avant tout code du domaine et le contrat 0.4.0 gardé intact **afin que** le code rejoigne le
  fichier (ADR-013) et que rien ne casse.
- **Exigences couvertes** : NFR-E05, NFR-E06, NFR-E07 (exemples), SEC-019, SEC-020 (bornes),
  SEC-021 ; I-16 ; NFR-E11 (bras `None` de l'associé et du déploiement) ; A-2, QA-5.
- **Critères (Gherkin)** :
  - `Étant donné docs/contrat/openapi.yaml en version 0.5.0, alors il ajoute les 22 valeurs entite.entite.<Nom> de TypeMessage (rattachées à ADCON), la valeur entite.entite de FluxType, les 11 charges fermées de l'architecture § 9.2, les types Entite et DecisionOrgane, les routes GET /v1/entites/{entite_id} et GET /v1/entites/{entite_id}/decisions/{decision_id}, et les quatre codes de refus nouveaux ; chaque nouveau schéma a additionalProperties: false, ses exemples et ses contre-exemples.`
  - `Étant donné la copie figée docs/contrat/reference/openapi-0.4.0.yaml dont l'empreinte SHA-256 égale celle du fichier au tag tranche-1, quand le gate contrat compare 0.5.0 à cette copie, alors il est vert ; tout retrait ou changement listé à l'architecture § 9.4 le rend rouge.`
  - `Étant donné les types Rust de kongruenz-contrat (deny_unknown_fields), alors chaque exemple est accepté et chaque contre-exemple refusé par le schéma et par serde, à l'identique.`
  - `Étant donné l'exemple de chaque charge, alors il est refusé par chacun des autres schémas de charge, ceux de 0.4.0 compris (exclusivité deux à deux, Charge untagged).`
  - `Les match exhaustifs de associe-application et de deploiement-application reçoivent les nouvelles variantes dans leur bras sans effet ; leurs tests et mutants restent verts.`
- **Classes de tests** :
  - `@happy` — un exemple par charge et par type de lecture, accepté des deux côtés ; tous les exemples et contre-exemples existants (108 fichiers de `docs/contrat/exemples/` au 2026-12-20) passent inchangés ; non-rupture verte.
  - `@negative` — champ en trop, forme hors liste (`fr`, `sas`), voix ou résultat hors liste, objet de décision hors des sept types, titre de type inconnu, `Personne` hors motif, UUID mal formé → refusés des deux côtés.
  - `@edge` — `fondateurs` à 1 et à 16 acceptés, à 0 et à 17 refusés, doublon refusé ; `administrateurs_initiaux` vide et à 16 acceptés, à 17 refusé ; `plafond` à 1 et 3 acceptés, 0 et 4 refusés ; listes de la vue à 200 éléments acceptées, à 201 refusées ; versions de forme à 200 acceptées, à 201 refusées ; `corrige` présent ou absent (bornes : QS-1, tranchée par le PO le 2026-12-20).
  - `@security` — SEC-019 : un champ `survenu_le`, `date` ou `acteur` glissé dans chaque charge est refusé ; SEC-021 : exclusivité deux à deux prouvée, et le test qui parcourt les types de charge échoue sur un champ texte non contraint ; SEC-020 : chaque tableau a un `maxItems` (contre-exemple par tableau) ; NFR-E07 : aucun exemple ne porte de nom de personne.
- **Mutants déclarés** :
  - `M-NFR-E05-1` à `M-NFR-E05-5` (sur une copie de 0.5.0 : retire un chemin ; retire une valeur d'énumération de 0.4.0 ; change un `additionalProperties` ; ajoute un champ requis à un schéma de 0.4.0 ; change une borne d'une propriété de 0.4.0) ; tués par le test de non-rupture du gate `contrat`.
  - `M-SEC-021-1` (retire un champ requis d'une charge pour qu'elle recouvre une autre ; tué par le test d'exclusivité ; `cwe = "CWE-20"`).
  - `M-SEC-019-1` (ajoute une propriété facultative `survenu_le` à `ChargeAdmettreMembre` ; tué par son contre-exemple ; `cwe = "CWE-345"`).
  - `M-SEC-020-1` (retire le `maxItems` de `fondateurs` ; tué par son contre-exemple ; `cwe = "CWE-770"`).
  - `M-SEC-021-3` (retire `deny_unknown_fields` du type Rust `ChargeVoter` ; tué par les tests de `kongruenz-contrat` ; `cwe = "CWE-20"`). *(Validateur : renuméroté depuis `M-ADR-013-6`, ADR-013 tenant déjà cinq mutants au catalogue.)*
- **Couches** : contrat (`docs/contrat/`, schémas, exemples, copie figée) → types de transport (`crates/kongruenz-contrat`, `table_vocabulaires_entite`) → bras sans effet de `associe-application` et `deploiement-application`. Aucun domaine d'entité (il vient après, A-2).
- **Gates** : `contrat`, `unit`, `lint`, `verify`, `mutants`, `doc-vivante` et `a-confirmer` (non-régression).
- **Dépendances** : E0.1.
- **Points d'arrêt** : **le test de non-rupture rouge sur un type de 0.4.0 est un arrêt** (A-4). À l'acceptation de E0.2, les 22 noms et le flux `entite.entite` sont figés (A-2) : les changer ensuite est un arrêt. Les bornes figées par 0.5.0 sont celles de QS-1, tranchée par le PO le 2026-12-20 : au plus 16 fondateurs, 0 à 16 administrateurs initiaux, 200 éléments par liste de la vue, 200 versions de forme.
- **Estimation** : **L** (1 j) · **5 tours**.

## Épopée E1 — L'entité et ses organes · Must

### Story E1.1 — Constituer une entité fictive « Belgique / ASBL », ses deux organes et l'organe désigné
- **En tant que** associé fondateur, **je veux** proposer la constitution d'une entité en citant
  ses fondateurs, puis que chacun y consente, **afin qu'**une personne morale fictive existe, avec
  ses deux organes, ses membres fondateurs et ses administrateurs initiaux.
- **Exigences couvertes** : FR-E01, FR-E03, FR-E02 (identité opaque, I-2), FR-E20 (porteur du
  plafond de l'entité) ; NFR-E01, NFR-E02, NFR-E03, NFR-E04 ; SEC-014, SEC-019, SEC-021 ;
  I-1 à I-6, I-16 ; QP1, QA-1, QA-3.
- **Critères (Gherkin)** :
  - `Étant donné une personne A qui propose la constitution de l'entité E (forme be/asbl, plafond 3) en citant les fondateurs A et B et l'administrateur initial A, quand A puis B consentent, alors E est constituee au dernier consentement, porte exactement un organe assemblee_generale et un organe organe_administration, l'organe désigné, deux qualités de membre ouvertes et le mandat de A dans l'organe d'administration ; le flux entite.entite/E compte trois entrées chaînées et signées, vérifiées intactes.`
  - `Étant donné une constitution dont B n'a pas consenti, alors E reste en_constitution : aucune qualité, aucun mandat.`
  - `Étant donné une commande de l'entité, alors le plafond passé au noyau comme Plafonds.entite est relu de l'agrégat replié (le plafond proposé pour les actes de constitution), jamais de l'enveloppe.`
  - `La date de chaque fait est survenu_le du serveur ; l'acteur est le sujet du jeton.`
- **Classes de tests** :
  - `@happy` — deux fondateurs, deux consentements, une entité, deux organes, deux qualités, un mandat initial, chaîne intacte (flux 1 du PRD § 9).
  - `@negative` — consentement sur une entité inconnue (`objet_inconnu`) ; consentement d'une personne non citée (`sans_titre`) ; administrateur initial qui n'est pas un fondateur cité (refusé, QA-3) ; proposition rejouée sous un autre `message_id` sur une entité qui existe (refusée, code fixé par E0.2) ; charge d'un autre type sous `ProposerConstitution` (concordance).
  - `@edge` — **un seul fondateur cité, qui consent seul : entité constituée** (asbl-deux-membres non codée) ; `administrateurs_initiaux` vide accepté ; second consentement du même fondateur sans effet (I-4) ; même message 100 fois en concurrence, un fait ; deux consentements concurrents : l'un reçoit `conflit_de_version`, renvoyé, l'entité est constituée ; deux constitutions concurrentes de deux `entite_id` : deux entités distinctes.
  - `@security` — SEC-014 : jetons `Agent` et `Service` porteurs de `entite:constituer` refusés sur les deux commandes, rien d'écrit ; jeton sans la portée → `hors_portee` ; NFR-E02 : jeton expiré, de niveau insuffisant, révoqué → refus typé, journalisé sans le jeton ; SEC-019 : aucun champ de la charge ne fixe date ni acteur ; SEC-021 : la concordance type ↔ charge est vérifiée par le cas d'usage ; NFR-E03 : signataire indisponible → refus, aucune entrée partielle ; I-2 : le repli refuse un fait dont l'`entite_id` diffère de celui du flux.
- **Mutants déclarés** :
  - `M-SEC-014-1` (l'exigence `personne_seulement` n'est plus tirée de la table des actes, forcée à faux ; `cwe = "CWE-862"`).
  - `M-FR-E01-1` (`Agent` ajouté à la ligne `ProposerConstitution` ; `cwe = "CWE-862"`), `M-FR-E01-2` (idem `ConsentirConstitution` ; `cwe = "CWE-862"`).
  - `M-FR-E01-3` (constituée au premier consentement au lieu du dernier), `M-FR-E01-4` (consentement d'une personne non citée admis ; `cwe = "CWE-863"`), `M-FR-E01-5` (administrateur initial hors des fondateurs admis).
  - `M-SEC-021-2` (concordance type ↔ charge retirée du cas d'usage ; `cwe = "CWE-20"`).
- **Couches** : domaine (agrégat `Entite`, `Forme`, `Organe`, `Fondateur`, `TABLE_DES_ACTES` avec ses deux premières lignes, repli) → cas d'usage (traitement d'une commande sur le modèle du déploiement, table des portées `entite:constituer`, idempotence, scellé) → adaptateurs (`entite-http` : `prend`/`executer` ; `PontEntite` au binaire, mêmes habilitations, révocations, signataire, horloge et magasin que l'associé) → contrat (relu, inchangé).
- **Gates** : `unit`, `mutants`, `lint`, `verify`, `contrat`, `doc-vivante` (flux 1 dans `docs/vivante/os-entite.feature`).
- **Dépendances** : E0.1, E0.2.
- **Points d'arrêt** : aucun prévu. Premier fait d'entité écrit, en données fictives seulement (A-5).
- **Estimation** : **L** (1 j) · **5 tours**.

### Story E1.2 — Réécrire la forme par décision adoptée, identité stable
- **En tant que** associé, **je veux** que la forme soit réécrite dans une nouvelle version par une
  décision adoptée, l'identifiant restant le même, **afin que** l'entité survive plus tard à une
  transformation sans perdre son histoire.
- **Exigences couvertes** : FR-E02 ; NFR-E01, NFR-E04 ; SEC-014, SEC-018 ; I-2, I-13 ; QP4 ; S7.
- **Critères (Gherkin)** :
  - `Étant donné une décision de l'assemblée générale close au résultat adoptee, d'objet reecrire_forme (be/asbl), quand une personne qui a voix dans cet organe enregistre ReecrireForme en la citant, alors FormeReecrite porte la version 2, l'identifiant de l'entité est inchangé, et la version 1 se relit dans l'agrégat replié et dans la chaîne.`
- **Classes de tests** :
  - `@happy` — forme courante relue en version 2, version 1 lisible, même `entite_id`.
  - `@negative` — décision non close, rejetée, sans suite ou déjà exécutée → `decision_non_adoptee` ; décision d'un autre objet → `cible_differente` ; enregistrant sans voix dans l'organe qui a décidé → `sans_titre`.
  - `@edge` — deux réécritures successives : versions 1 et 2 lisibles, courante 3 ; enregistrement rejoué 100 fois en concurrence, un fait.
  - `@security` — SEC-014 : jeton `Agent` porteur de `entite:enregistrer` refusé ; aucune transformation de droit n'est exprimable (la seule forme représentable reste be/asbl ; asbl-transformation-sc non codée) ; I-2 : aucun fait ne change l'identifiant.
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
  I-9, I-10, I-16 ; QP3, QP5.
- **Critères (Gherkin)** :
  - `Étant donné une entité constituée où A tient un mandat ouvert dans l'organe d'administration, quand A propose sous ce mandat une décision d'objet reference, alors DecisionProposee porte l'organe, l'objet de forme fermée et l'état proposee.`
  - `Étant donné une décision proposee à l'assemblée générale et B dont la qualité de membre est ouverte, quand B vote pour sous sa qualité, alors VoixExprimee porte la décision, la valeur et le titre.`
  - `Étant donné la voix de B déjà exprimée, quand B renvoie la même valeur, alors rien n'est écrit ; quand B envoie une valeur différente, alors voix_deja_exprimee et rien n'est écrit.`
- **Classes de tests** :
  - `@happy` — proposition auditée, visible `proposee` ; deux titulaires votent, deux voix tracées.
  - `@negative` — proposer ou voter sans titre dans l'organe → `sans_titre` ; voter dans l'organe d'administration sous une qualité de membre, ou à l'assemblée générale sous un mandat → `sans_titre` (QP3) ; décision ou organe inconnus de l'entité → `objet_inconnu` ; objet dont la référence ne désigne aucun objet de l'entité (qualité ou mandat inconnus pour retirer ou clore) → refus ; `corrige` qui ne désigne aucune décision de l'entité → `objet_inconnu`.
  - `@edge` — deux propositions de même objet coexistent, chacune son identifiant ; même voix 100 fois en concurrence, un fait ; deux voix concurrentes de deux titres : l'une reçoit `conflit_de_version`, renvoyée, deux voix au final.
  - `@security` — SEC-014 : jetons `Agent` et `Service` porteurs de `entite:proposer` ou `entite:voter` refusés ; SEC-015 : voter sous le mandat d'une autre personne, sous un titre clos, ou sous un titre d'un autre organe → `sans_titre` ; SEC-016 : la première voix est définitive ; aucun champ de texte libre n'existe (I-16, contrat).
- **Mutants déclarés** :
  - `M-FR-E10-1` (`Agent` ajouté à la ligne `ProposerDecision` ; `cwe = "CWE-862"`), `M-FR-E11-1` (idem `Voter` ; `cwe = "CWE-862"`).
  - `M-SEC-015-1` (retire la comparaison « titulaire du titre = acteur de l'enveloppe » ; `cwe = "CWE-639"`), `M-SEC-015-2` (retire « titre ouvert » ; `cwe = "CWE-863"`), `M-SEC-015-3` (retire « titre dans l'organe de la décision » ; `cwe = "CWE-863"`).
  - `M-SEC-016-1` (une seconde voix différente remplace la première ; `cwe = "CWE-863"`).
- **Couches** : domaine (`DecisionOrgane`, `Objet`, `Voix`, `Titre`, lignes `ProposerDecision` et `Voter`, résolution du titre I-9) → cas d'usage (portées `entite:proposer`, `entite:voter` ; organe concerné pour le plafond) → adaptateurs (aiguillage des deux types) → contrat (relu).
- **Gates** : `unit`, `mutants`, `lint`, `verify`, `contrat`.
- **Dépendances** : E1.1 (titres ouverts par la constitution : qualités des fondateurs, mandats initiaux).
- **Points d'arrêt** : aucun prévu.
- **Estimation** : **L** (1 j) · **5 tours**.

### Story E3.2 — Constater le résultat et clore, sans calcul ; le silence ne tranche rien
- **En tant que** personne qui a voix dans l'organe, **je veux** constater le résultat d'une
  décision **afin qu'**elle soit close sous mon titre, sans que l'OS compte les voix à ma place.
- **Exigences couvertes** : FR-E12, FR-E13, FR-E03 (l'organe désigné ne tranche rien) ; NFR-E01,
  NFR-E04, NFR-E09 ; SEC-014, SEC-016, SEC-010 (étendu) ; I-6, I-11, I-12 ; Q5, QP5 ; S1, S6.
- **Critères (Gherkin)** :
  - `Étant donné une décision proposee qui a reçu deux voix pour, quand une personne qui a voix dans l'organe constate adoptee, alors ResultatConstate porte le résultat et le titre de qui constate, la décision passe close, et la chaîne de l'entité vérifie intacte.`
  - `Étant donné une voix pour et une voix contre, quand un titulaire constate sans_suite, alors la décision se clôt sur ce résultat ; aucune règle ne tranche le partage.`
  - `Étant donné une décision proposee sans voix ni constat, quel que soit le nombre de commandes traitées ensuite, alors elle reste proposee : aucune échéance, aucun abonné, aucun organe désigné ne la tranche.`
  - `Étant donné une décision close, alors toute voix ou tout second constat est refusé ; une correction est une nouvelle décision dont corrige cite la première, qui reste inchangée.`
- **Classes de tests** :
  - `@happy` — deux voix pour, constat `adoptee`, décision close, chaîne intacte (flux 2) ; partage un contre un clos `sans_suite` (flux 6).
  - `@negative` — constat sans titre dans l'organe → `sans_titre` ; voix ou second constat sur une décision close → `objet_clos` ; décision inconnue → `objet_inconnu`.
  - `@edge` — constat sans aucune voix exprimée, accepté ; **constat `adoptee` avec une voix pour sur deux titulaires, accepté** (asbl-quorum, asbl-majorites non codées) ; deux constats concurrents : un gagne, l'autre `conflit_de_version` puis `objet_clos` ; correction par une nouvelle décision citant la première.
  - `@security` — SEC-014 : jetons `Agent` et `Service` porteurs de `entite:constater` refusés (flux 3, avec la proposition et la voix de E3.1) ; SEC-016 : voix après clôture refusée (flux 4, avec la voix sans titre et la voix en double) ; SEC-010 étendu : un test affirme qu'aucun abonné du processus ne produit de commande ni de `ResultatConstate`, et qu'aucun fait de résultat ne vient d'une nature autre que `Personne`.
- **Mutants déclarés** :
  - `M-FR-E12-1` (`Agent` ajouté à la ligne `ConstaterResultat` ; `cwe = "CWE-862"`).
  - `M-SEC-016-2` (voix acceptée en situation `close` ; `cwe = "CWE-863"`), `M-SEC-016-3` (second constat accepté ; `cwe = "CWE-362"`).
  - `M-FR-E13-1` (introduit une comparaison du résultat aux voix, `adoptee` refusé sans majorité des voix exprimées ; tué par le `@edge` « une voix sur deux » : preuve d'absence de règle, RP1).
- **Couches** : domaine (ligne `ConstaterResultat`, gardes I-11 et I-12, `corrige`) → cas d'usage (portée `entite:constater`) → adaptateurs (aiguillage) → contrat (relu) → doc vivante.
- **Gates** : `unit`, `mutants`, `doc-vivante` (flux 2, 3, 4, 6), `lint`, `verify`.
- **Dépendances** : E3.1.
- **Points d'arrêt** : aucun prévu.
- **Estimation** : **M** (0,75 j) · **3 tours**.

## Épopée E2 — Membres et mandats · Must

### Story E2.1 — Enregistrer une décision adoptée : admettre, retirer, ouvrir et clore un mandat
- **En tant que** personne qui a voix dans l'organe qui a décidé, **je veux** enregistrer
  l'exécution d'une décision adoptée **afin que** la composition de l'entité et ses mandats soient
  tracés, datés et rattachés à la décision qui les fonde.
- **Exigences couvertes** : FR-E04, FR-E05, FR-E06, FR-E07 ; NFR-E01, NFR-E04 ; SEC-014, SEC-015,
  SEC-018 ; I-7, I-8, I-9, I-13, I-15 ; QP2, QP3, QA-2.
- **Critères (Gherkin)** :
  - `Étant donné une décision de l'entité close au résultat adoptee, d'objet admettre_membre (personne P, qualité q), quand une personne qui a voix dans l'organe qui a décidé enregistre AdmettreMembre (P, q) en la citant, alors MembreAdmis ouvre la qualité q de P et cite la décision, qui est désormais exécutée.`
  - `Étant donné un enregistrement dont un champ diffère de l'objet décidé, alors cible_differente et rien n'est écrit ; étant donné une décision non close, rejetee, sans_suite ou déjà exécutée, alors decision_non_adoptee.`
  - `De même pour RetirerMembre, OuvrirMandat (organe d'administration seulement) et CloreMandat ; la compétence de l'organe qui a décidé n'est pas jugée.`
- **Classes de tests** :
  - `@happy` — admettre, retirer, ouvrir, clore, chacun citant sa décision adoptée ; historique relu, chaîne intacte.
  - `@negative` — décision inconnue (`objet_inconnu`), non close, rejetée, sans suite, déjà exécutée (`decision_non_adoptee`), d'un autre objet (`cible_differente`) ; personne déjà membre (I-7) ; qualité déjà close ; mandat déjà ouvert pour cette personne dans cet organe (I-8) ; mandat dans l'assemblée générale (I-8, QP3) ; mandat inconnu ou déjà clos.
  - `@edge` — **retrait du dernier membre accepté** ; **ouverture d'un seul mandat dans un organe d'administration vide, acceptée** (asbl-deux-administrateurs non codée) ; clôture du dernier mandat acceptée, une décision en cours de cet organe reste `proposee` ; le retrait ne clôt aucun mandat (I-15) ; personne retirée puis réadmise : deux qualités distinctes ; enregistrement rejoué 100 fois en concurrence, un fait ; deux enregistrements concurrents de la même décision : un seul (une exécution) ; voix concurrente à la clôture du mandat : jugée avant ou après, jamais entre ; voix après la clôture du mandat → `sans_titre`.
  - `@security` — SEC-014 : jeton `Agent` porteur de `entite:enregistrer` refusé sur les quatre commandes ; SEC-018 : une décision d'une autre entité ne peut pas être citée ; double exécution refusée ; SEC-015 (QA-2) : enregistrant sans voix dans l'organe qui a décidé → `sans_titre` ; une clôture de mandat ne réécrit aucune voix exprimée ; aucun montant n'est exprimable (asbl-mandat-gratuit non codée).
- **Mutants déclarés** :
  - `M-FR-E04-1`, `M-FR-E05-1`, `M-FR-E06-1`, `M-FR-E07-1` (`Agent` ajouté à la ligne de chaque acte ; `cwe = "CWE-862"`).
  - `M-SEC-018-1` (garde « même entité » retirée), `M-SEC-018-2` (« close » retirée), `M-SEC-018-3` (« `adoptee` » retirée), `M-SEC-018-4` (« objet identique champ à champ » retirée), `M-SEC-018-5` (« une seule exécution » retirée) ; `cwe = "CWE-863"` pour 1 à 3 et 5, `cwe = "CWE-345"` pour 4.
  - `M-FR-E04-2` (une seconde qualité ouverte admise pour la même personne, I-7), `M-FR-E06-2` (mandat admis dans l'assemblée générale, I-8).
- **Couches** : domaine (`QualiteDeMembre`, `Mandat`, quatre lignes, garde I-13 commune, I-7, I-8, I-15) → cas d'usage (portée `entite:enregistrer`, organe concerné = celui de la décision citée) → adaptateurs (aiguillage des quatre types) → contrat (relu).
- **Gates** : `unit`, `mutants`, `lint`, `verify`.
- **Dépendances** : E3.2 (une décision close et adoptée).
- **Points d'arrêt** : aucun prévu.
- **Estimation** : **L** (1 j) · **5 tours**.

## Épopée E4 — Durcir sans affaiblir · Should

### Story E4.1 — Plafond de la chaîne, durcir le plafond d'un organe, jamais l'affaiblir
- **En tant que** personne qui a voix dans un organe, **je veux** fixer pour cet organe, par une
  décision adoptée, un plafond plus strict que celui de l'entité **afin qu'**une fille durcisse la
  règle de son parent sans jamais l'affaiblir.
- **Exigences couvertes** : FR-E20, FR-E21 ; NFR-E01, NFR-E04, NFR-E11 ; SEC-014, SEC-017, SEC-018 ; I-13,
  I-14 ; Q6, QA-4 ; S4.
- **Critères (Gherkin)** :
  - `Étant donné une entité au plafond 3 et une décision adoptee d'objet durcir_plafond (organe d'administration, 2), quand elle est enregistrée, alors PlafondDurci est écrit, et le plafond effectif d'une commande de cet organe est le plus strict du rôle, de l'entité et de l'organe.`
  - `Étant donné un plafond demandé plus lâche que celui de l'entité, ou que le plafond courant de l'organe, ou sous le niveau requis par les commandes de l'organe, alors plafond_affaibli et rien n'est écrit.`
  - `Le plafond de l'associé et du déploiement reste la constante Niveau(3).`
- **Classes de tests** :
  - `@happy` — organe durci ; commande de niveau suffisant acceptée sous le plafond de la chaîne.
  - `@negative` — plafond plus lâche que celui de l'entité → `plafond_affaibli` ; commande d'un niveau insuffisant pour le plafond effectif → `niveau_insuffisant`.
  - `@edge` — plafond égal à celui de l'entité accepté ; durci à 2 puis demande de retour à 3 → `plafond_affaibli` (QA-4 : pas de remontée) ; plafond de l'entité égal à celui du rôle ; organe sans plafond propre = celui de l'entité ; propriété (`proptest`) : `plafond_de_chaine` n'excède aucun maillon et égale l'un d'eux.
  - `@security` — SEC-017 : le plafond de contrôle est relu de l'agrégat replié, jamais de la charge ni de l'enveloppe ; borne basse tenue (l'organe ne se verrouille pas) ; SEC-014 : jeton `Agent` refusé ; non-régression : plafonds de l'associé et du déploiement inchangés.
- **Mutants déclarés** :
  - `M-SEC-017-1` (comparaison « plafond demandé ≤ plafond de l'entité » inversée ; `cwe = "CWE-284"`), `M-SEC-017-2` (borne basse retirée ; `cwe = "CWE-284"`), `M-SEC-017-3` (plafond de l'entité pris de la charge au lieu de l'agrégat ; `cwe = "CWE-863"`).
  - `M-FR-E20-1` (`plafond_de_chaine` prend le plus lâche des maillons).
  - `M-FR-E21-1` (`Agent` ajouté à la ligne `DurcirPlafond` ; `cwe = "CWE-862"`).
- **Couches** : domaine (`plafond_de_chaine` pur, ligne `DurcirPlafond`, garde I-14, garde I-13 réutilisée) → cas d'usage (repli avant la revérification du niveau, `Plafonds.entite = min(entité, organe)`) → adaptateurs (aiguillage) → contrat (relu) → doc vivante.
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
  SEC-020 ; architecture § 5 (proposition au cockpit).
- **Critères (Gherkin)** :
  - `Étant donné une entité constituée avec une décision close, quand je lis GET /v1/entites/{entite_id} et GET /v1/entites/{entite_id}/decisions/{decision_id}, alors les réponses suivent les schémas Entite et DecisionOrgane de 0.5.0, sans acteur d'enveloppe, sans jti, sans charge brute, et joignent l'état de la chaîne vérifiée à la lecture.`
  - `Étant donné le binaire redémarré sur la même base PostgreSQL, alors la vue de l'entité est reconstruite à l'identique depuis l'audit.`
  - `Étant donné les faits d'une entité, quand je lis GET /v1/audit/entite.entite/{entite_id}/verification, alors intacte avec le nombre d'entrées ; après la retouche en base d'un champ couvert, rompue avec la version et la raison.`
  - `La vue de l'associé (GET /v1/faits) ignore les faits de l'entité ; PageFaits.chaine garde son sens.`
- **Classes de tests** :
  - `@happy` — entité avec ses deux organes, ses membres, ses mandats, une décision avec voix et constat ; chaîne intacte.
  - `@negative` — écriture sur une route de lecture refusée ; entité ou décision inconnue, ou identifiant hors forme → 404 ; chaque champ couvert retouché, une entrée supprimée ou insérée → rompue, avec sa raison (flux 7).
  - `@edge` — entité sans décision ; flux réduit à la proposition de constitution ; chaîne rompue affichée comme telle ; liste à sa borne `maxItems`.
  - `@security` — SEC-020 : ni acteur, ni `jti`, ni charge dans les réponses (test par schéma et par recherche de valeurs semées) ; SEC-012 : un fait forgé ou non signé est refusé par `VueEntites` et compté ; entrée re-signée par une clé inconnue → `cle_inconnue` ; une nature `Agent` lit sans pouvoir agir ; la vue n'a aucune poignée sur le bus de commandes (typage).
- **Mutants déclarés** : `M-SEC-012-2` (`VueEntites` applique un fait sans vérifier sa signature ; `cwe = "CWE-345"`), `M-SEC-020-2` (la lecture expose l'acteur de l'enveloppe ; `cwe = "CWE-200"`), `M-FR-E30-1` (la vue de l'associé applique les faits de l'entité).
- **Livrable joint** : `docs/propositions/cockpit-lecture-entite.md`, proposition de lecture des deux routes par le cockpit, adressée à l'humain ; aucun fichier de Foyer modifié par un agent ; aucun droit d'écriture demandé au cockpit.
- **Couches** : cas d'usage (`VueEntites`, `rejouer`, `LectureEntites`) → adaptateurs (port `LectureEntite` et deux routes dans `associe-http`, `PontLectureEntite` au binaire, flux `entite.entite` sur la route de vérification existante) → contrat (relu) → services (PostgreSQL éphémère).
- **Gates** : `unit`, `contrat`, `services` (`KZ_SERVICES=1`), `mutants`, `doc-vivante` (flux 7), `plancher` (aucune migration), `lint`, `verify`.
- **Dépendances** : E1.1 ; E3.2 pour la lecture d'une décision close.
- **Points d'arrêt** : aucun prévu. Si un index de lecture s'avérait nécessaire : migration additive avec sa descente, signalée au PO avant d'écrire ; non additive : arrêt (A-6).
- **Estimation** : **L** (1 j) · **4 tours**.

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
  - `@negative` — jeton d'une personne fictive sans portée `entite:*` → `hors_portee` ; jeton du client d'agent → refusé.
  - `@edge` — rejeu de la livraison (le pod roule) : la vue de l'entité est reconstruite depuis l'audit, identique ; vérification de chaîne intacte après rejeu.
  - `@security` — aucune portée `entite:*` accordée au client d'agent ni de service dans le modèle du royaume (test sur le modèle) ; journaux propres (SEC-020, NFR-E08) ; gate `plancher` vert (NFR-E07, image analysée) ; aucun flux réseau ni secret nouveau.
- **Mutants déclarés** : `M-SEC-014-2` (le modèle du royaume accorde `entite:voter` au client d'agent ; tué par le test du modèle ; `cwe = "CWE-862"`), `M-SEC-020-3` (l'adaptateur journalise la charge d'une commande d'entité refusée ; tué par `script:harness/autotest-journaux.sh` ou le test de journal de l'adaptateur ; `cwe = "CWE-532"`).
- **Couches** : IaC et harnais (`harness/keycloak/royaume.json.modele`, `harness/flux-os.py`, `harness/livrer-local.sh`) ; aucun domaine, aucun contrat.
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
  - `Chaque marquage de ce fichier a sa ligne dans docs/pilotage/a-confirmer.md ; le gate a-confirmer est vert.`
  - `Le fichier renvoie, pour chaque règle dont l'absence se prouve, au test @edge qui la prouve : un fondateur seul (E1.1), dernier membre retiré et un administrateur seul (E2.1), une voix sur deux (E3.2).`
- **Classes de tests** :
  - `@happy` — la liste se lit, quinze identifiants, tous uniques (test joué par `unit`).
  - `@negative` — une règle sans ligne à l'inventaire rougit le gate `a-confirmer` (autotest du gate, harnais).
  - `@edge` — une version 2 d'une règle, rédigée selon la procédure, garde la version 1 lisible.
  - `@security` — aucune commande ni aucun crate ne lit ce fichier (test qui cherche son chemin dans les sources et n'en trouve aucun) ; aucune portée d'écriture n'existe pour un agent de veille (lien avec E5.2).
- **Mutants déclarés** : aucun nouveau ; la règle est tenue par l'autotest du gate `a-confirmer` (harnais) et par les mutants d'absence `M-FR-E13-1` (E3.2) et des `@edge` cités.
- **Couches** : documentation du domaine et inventaire ; aucun code.
- **Gates** : `a-confirmer`, `unit`, `harnais`.
- **Dépendances** : E0.1 (peut avancer en parallèle de tout le reste ; les renvois aux tests `@edge` se complètent à mesure, au plus tard avant E5.2).
- **Points d'arrêt** : aucun prévu ; aucune règle n'est tranchée ni codée (elle attend un juriste, puis le PO).
- **Estimation** : **S** (0,5 j) · **2 tours**.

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
| 0 | E0.1 → E0.2 ; E6.1 en parallèle dès E0.1 | habilitant ; le contrat et les noms figés avant tout code du domaine (A-2) |
| 1 | E1.1 | premier fait de l'entité ; titres ouverts par la constitution (amorçage, RP3) |
| 2 | E3.1 → E3.2 | l'enregistrement cite une décision close et adoptée (QP2) : la décision précède les membres |
| 3 | E2.1, puis E1.2 et E4.1 en parallèle ; E5.1 en parallèle dès E3.2 | E1.2 et E4.1 réutilisent la garde I-13 de E2.1 |
| 4 | E5.2 | livraison et test de vérité, en dernier |

Chemin critique : E0.1, E0.2, E1.1, E3.1, E3.2, E2.1, E4.1 (ou E1.2), E5.2, soit 8 stories en
série. Les épopées du PRD gardent leur numéro ; l'ordre de fabrication n'est pas celui des
numéros (E3 avant E2, E1.2 après E2.1), et chaque story déclare ses dépendances.

## Estimation chiffrée

| Couche dominante | Stories | Σ jours (horloge, supervision) | Σ tours (passes d'agent) |
|---|---|---|---|
| Domaine et cas d'usage | E1.1, E1.2, E2.1, E3.1, E3.2, E4.1 | 5,00 | 23 |
| Adaptateurs (lecture, services) | E5.1 | 1,00 | 4 |
| Frontend | — (hors scope) | 0 | 0 |
| Contrat et CI | E0.1, E0.2 | 1,50 | 7 |
| IaC et livraison | E5.2 | 1,00 | 5 |
| Documentation du domaine | E6.1 | 0,50 | 2 |
| **Sous-total** | **11 stories** | **9,00** | **41** |
| Émergence 20 % | | 1,80 | 8 |
| **Total** | | **≈ 10,8 j** | **≈ 49 cycles** |

- **Coût superviseur** = Σ jours × taux du pair ÷ ratio de supervision (abaque § 1) : c'est le poste
  dominant ; il comprend la relecture des revues des gardiens et l'acceptation de chaque story.
- **Coût modèle** = Σ cycles × coût d'un cycle ; négligeable devant le précédent.
- **Comparaison au brief (§ 18)** : 6 à 10 stories et 25 à 45 cycles annoncés. Ce découpage donne
  11 stories (14 candidates du PRD regroupées), une de plus que la fourchette, et 41 cycles hors
  réserve, dans la fourchette ; 49 avec la réserve, au-dessus. Le brief comptait 2 à 4 jours de relecture et d'arbitrage ; les
  jours d'horloge ci-dessus ne s'y comparent pas directement (ce sont des jours par story, pas de la
  seule relecture) : le pilotage convertit l'un en l'autre. Seed : la tranche (27 stories,
  ≈ 26 j, ≈ 115 cycles) ; l'OS d'entité réutilise noyau, contrat, audit, jetons et harnais.

## Matrice de traçabilité exigence → story

| Exigence | Stories | Exigence | Stories |
|---|---|---|---|
| FR-E01 | E1.1 | NFR-E01 | E1.1, E1.2, E2.1, E3.1, E3.2, E4.1 |
| FR-E02 | E1.2 (identité opaque : E1.1) | NFR-E02 | E1.1, E5.2 |
| FR-E03 | E1.1, E3.2 | NFR-E03 | E1.1, E5.1 |
| FR-E04 | E2.1 | NFR-E04 | E1.1, E1.2, E2.1, E3.1, E3.2, E4.1 |
| FR-E05 | E2.1 | NFR-E05 | E0.2 |
| FR-E06 | E2.1 | NFR-E06 | E0.2 |
| FR-E07 | E2.1 | NFR-E07 | E0.2, E5.2 |
| FR-E10 | E3.1 | NFR-E08 | E5.2 |
| FR-E11 | E3.1 | NFR-E09 | E3.2, E6.1 |
| FR-E12 | E3.2 | NFR-E10 | E0.1 (puis `verify` à chaque story) |
| FR-E13 | E3.2 | NFR-E11 | E0.2, E4.1, E5.2 (puis `ci.sh` à chaque story) |
| FR-E20 | E4.1 (porteur : E1.1) | NFR-E12 | E5.1 (aucune migration ; `plancher` à chaque story) |
| FR-E21 | E4.1 | NFR-E13 | E5.2 (mesure) |
| FR-E30 | E5.1 | SEC-014 | E1.1, E1.2, E2.1, E3.1, E3.2, E4.1, E5.2 |
| FR-E31 | E5.1 | SEC-015 | E3.1, E2.1 |
| FR-E40 | E6.1 | SEC-016 | E3.1, E3.2 |
| | | SEC-017 | E4.1 |
| | | SEC-018 | E2.1, E1.2, E4.1 |
| | | SEC-019 | E0.2, E1.1 |
| | | SEC-020 | E0.2, E5.1, E5.2 |
| | | SEC-021 | E0.2, E1.1 |
| | | SEC-010 (étendu), SEC-012 | E3.2 ; E5.1 |

**Couverture** : 16 FR sur 16, 13 NFR sur 13, 8 SEC sur 8 (SEC-014 à SEC-021), plus SEC-010 et
SEC-012 prolongés ; chaque exigence couverte au moins une fois.

**Invariants de l'architecture (§ 2.3) → story** : I-1 E1.1 (puis chaque acte) · I-2 E1.1, E1.2 ·
I-3, I-4, I-5 E1.1 · I-6 E1.1, E3.2 · I-7, I-8 E2.1 · I-9 E3.1 (repris par E3.2, E2.1) · I-10 E3.1 ·
I-11, I-12 E3.2 · I-13 E2.1 (repris par E1.2, E4.1) · I-14 E4.1 · I-15 E2.1 · I-16 E0.2, E1.1.

**Flux de doc vivante (PRD § 9) → story** : 1 E1.1 · 2, 3, 4, 6 E3.2 · 5 E4.1 · 7 E5.1.

## Questions pour le PO

Seulement ce que les livrables validés ne tranchent pas. Option recommandée en premier.

| # | Question | Option recommandée | Alternative |
|---|---|---|---|
| QS-1 *(tranchée par le PO le 2026-12-20 : option recommandée, 16, 16, 200, et 200 versions de forme)* | Les bornes de taille entrent dans le contrat 0.5.0 et deviennent irréversibles à l'acceptation de E0.2 (le test de non-rupture rougit sur tout changement de borne). L'architecture les écrit `[hypothèse à valider : valeur]` : 1 à 16 fondateurs, 0 à 16 administrateurs initiaux, 200 par liste de la vue ; elle ne chiffre pas la borne des versions de forme. | **Retenir les valeurs de l'architecture (16, 16, 200) et 200 pour les versions de forme**, comme les autres listes de la vue | d'autres valeurs fixées par le PO avant E0.2 |

Le niveau requis des portées `entite:*` (`Niveau(1)`, architecture § 3) reste une hypothèse de
l'architecture ; le relever est un changement de politique réversible : la fabrication l'applique
tel quel, sans question.

---

*Dérivé du Manifeste Maury (CC BY-SA 4.0). Source : [`github.com/gilmry/manifest`](https://github.com/gilmry/manifest).*
