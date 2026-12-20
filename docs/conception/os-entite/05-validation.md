---
livrable: validation
projet: Kongruenz, OS d'entité (l'entité et ses organes), au-dessus de l'OS d'associé
persona: 05-validateur (BMAD, TOGAF phase F)
version: 0.2
date: 2026-12-20
redige_par: agent (rôle conception-bmad, persona 05-validateur)
entree:
  - docs/conception/os-entite/01-product-brief.md v0.2 (validé par le PO, Q1 à Q10)
  - docs/conception/os-entite/02-prd.md v0.2 (validé par le PO, QP1 à QP6)
  - docs/conception/os-entite/03-architecture.md v0.2 (validée par le PO, QA-1 à QA-5 ; A-2, A-3, A-5)
  - docs/adr/ADR-022-os-entite-un-agregat-en-event-sourcing.md (accepté)
  - docs/conception/os-entite/04-epics-stories.md v0.1 (Scrum Master), jugé
  - harness/mutants.py et tests/mutants/catalogue.toml (gate `mutants` réel)
  - docs/conception/os-entite/04-epics-stories.md v0.2 (commit 1e97c39), revalidée
porte: release « OS d'entité », phase A
signature_humaine:
  nom: —
  role: PO
  date: —
statut: PASS à la revalidation v0.2 (2026-12-20) ; le passage au pilotage attend le superviseur
---

# Rapport de validation croisée : stories de l'OS d'entité (v0.1)

*Livrable du Validateur · TOGAF phase F. Le validateur n'a écrit aucun des livrables jugés. Les
§ « Décisions du PO » du brief, du PRD et de l'architecture, et l'ADR-022, font autorité : ils ne
sont pas rejugés ici, seule la fidélité des stories à leur égard l'est.*

## Statut global : **PASS sous conditions** (CONCERNS au sens du gabarit)

**Fidelity score : 100/100.** La traçabilité est complète et les quatre classes sont présentes
partout ; mais un défaut rend le gate `mutants` rouge dès la première story qui déclare un mutant
d'acte (C-1), le contrat de la release n'existe pas encore à la sortie de BMAD (C-2, décision du
PO), et plusieurs cas de refus obligeraient un agent à deviner (C-3). On ne sort pas de BMAD : le
pipeline reboucle vers le Scrum Master (v0.2), puis revalidation. Aucune story ne passe à « Agent IA
Ready » avant la levée des conditions C-1 à C-7.

| Composante | Mesure | Points |
|---|---|---|
| Capacités du brief (§ 7.1 à 7.6) → FR | 6/6 | 25 |
| FR → couches d'architecture | 16/16 | 25 |
| FR → stories | 16/16 | 25 |
| Classes 4×N dans les stories | 44/44 (11 stories × 4) | 25 |
| **Total** | | **100** |

**QS-1** (bornes de taille, irréversibles à l'acceptation de E0.2) : **tranchée par le PO le
2026-12-20** (au plus 16 fondateurs, 0 à 16 administrateurs initiaux, 200 éléments par liste de la
vue, 200 versions de forme), information transmise par le pilote. Ce n'est plus une condition ; les
valeurs sont reportées dans E0.2 (correction M-5).

## 1. Cohérence DDD
- Glossaire cohérent brief → PRD → architecture → stories : ☑ (titre, qualité, mandat, organe désigné, plafond de la chaîne).
- Bounded contexts stables : ☑ (un seul OS d'entité, Q3 ; l'associé et le déploiement ne dépendent pas de l'entité).
- Invariants présents et codables : ☑ ; I-1 à I-16 rattachés chacun à une story (table « Invariants → story »).

## 2. Couverture SOLID
☑ Trois crates sur le modèle du déploiement, table des actes au domaine, aucun port nouveau au noyau.

## 3. Traçabilité
- Brief → PRD : ☑
- PRD → architecture : ☑
- PRD → stories : ☑. Matrice vérifiée ligne à ligne contre les « Exigences couvertes » de chaque story : trois écarts, corrigés (M-2, M-3). 16 FR, 13 NFR, SEC-014 à SEC-021, plus SEC-010 et SEC-012 prolongés. Aucune story sans exigence (E0.1 : NFR-E10 ; E5.2 : NFR-E02, E07, E08, E11, E13 ; E6.1 : FR-E40).

## 4. Architecture hexagonale
- Backend : ☑ ; ordre des couches domaine → cas d'usage → adaptateurs → contrat déclaré dans chaque story.
- Frontend : hors scope (archétype stateful api-first).

## 5. Glossaire → code : ☑ (architecture § 10).

## 6. BDD et documentation vivante : ☑
Les sept flux du PRD § 9 sont attribués : 1 E1.1 ; 2, 3, 4, 6 E3.2 ; 5 E4.1 ; 7 E5.1.

## 7. TDD : ☑, sous réserve de C-1 et C-7 (mutants).

## 7bis. Classes de tests 4×N
- Matrice 4×N par FR dans le PRD : ☑ (16 × 4)
- 4 classes dans chaque story : ☑ (11/11)
- Aucune FR orpheline d'une classe : ☑

## 7ter. Contrat API matérialisé
- Fichier OpenAPI présent : ☑ en 0.4.0 ; ☐ pour les routes et types de cette release (0.5.0 écrit par E0.2, pas en conception). Voir C-2.
- Chaque FR exposée a sa route dans le fichier : ☐ (§ 9.2 de l'architecture la décrit, le fichier ne la porte pas encore).
- Chaque réponse a un exemple : ☐ pour 0.5.0 (prévu par E0.2).
- Aucun ADR ne renvoie le fichier à la génération depuis le code : ☑ (ADR-013 : schémas écrits à la main, code qui rejoint le fichier).
- ADR de matérialisation : ☑ (ADR-013, inchangé).

Couverture partielle : **CONCERNS** au sens de `skills/contrat-api.md`, élément 0, pas FAIL (le
fichier existe, rien n'est renvoyé au code).

## 8. Readiness organisationnelle
Scrum à deux : ☑ · Nexus, SAFe : sans objet · ITIL : livraison locale et reconstruction de la tranche, inchangées.

## 9. « Agent IA Ready »
- Specs assez précises pour qu'un agent boucle sans deviner : ☐ (C-3, C-5, C-6).
- Critères d'acceptation testables : ☑ (Given/When/Then dans chaque story ; un gate nommé par critère).
- Points irréversibles marqués : ☑ (A-2 à l'acceptation de E0.2, non-rupture rouge, migration, dépendance hors ADR-016, destruction de la grappe livrée, changement de `Plafonds` du noyau).

## Vérifications demandées

| Point | Résultat |
|---|---|
| Given/When/Then testables | ☑ dans les 11 stories |
| Quatre classes par story | ☑ |
| Mutants conformes au gate réel | ☐ : C-1 (forme de `protege`), C-7 (sélection), M-1 (plafond de cinq dépassé par ADR-013, corrigé) |
| Convention `M-SEC-014-n` + `M-FR-E0x-n` | **Recevable sur le fond, cassée sur la forme.** Sur le fond : chaque mutant d'acte casse une ligne distincte de la table et est tué par le `@security` propre à la FR (PRD : chaque FR d'acte porte « jeton d'agent refusé ») ; les onze actes ont chacun le leur (FR-E01 ×2, E02, E04, E05, E06, E07, E10, E11, E12, E21), ce qui tient NFR-E01 ; aucun compte ne dépasse cinq (FR-E01 : 5 ; SEC-018 : 5 ; SEC-014 : 2). Sur la forme : le gate compte et contrôle la clé `protege`, dont le motif (`harness/mutants.py`, `PROTEGE`) n'admet ni `FR-E01` ni `NFR-E05` (C-1). La clé `cwe` est ignorée par le gate, sans erreur : ☑ |
| Matrice de traçabilité | ☑ après M-2 et M-3 |
| Ordre des couches et dépendances ; E3 avant E2 | ☑ E3 avant E2 est cohérent : les titres ouverts par la constitution (QP1, QA-3, RP3) suffisent à proposer, voter et constater, et l'enregistrement cite une décision close et adoptée (QP2). Deux trous d'ordre : C-5 (titre clos en E3.1) et C-6 (projection de la vue) |
| Aucune règle de droit codée | ☑ Scénarios de bord du PRD présents : un fondateur seul (E1.1), dernier membre retiré et un administrateur seul (E2.1), adoptée à une voix sur deux et constat sans voix (E3.2), aucun montant (E2.1), aucune transformation (E1.2), compétence d'organe non jugée (E2.1). Les bornes de taille (QS-1) sont des limites contre l'abus (CWE-770), pas un minimum légal. La borne basse du plafond (QA-4) est technique. Rien de caché trouvé |
| Aucune rupture du contrat 0.4.0 | ☑ par construction (ajout seul, copie figée au tag `tranche-1`, qui porte bien 0.4.0 ; bras sans effet de l'associé et du déploiement) ; C-7 pour que le test le prouve vraiment |
| E0.2 fige les noms avant tout code | ☑ E0.2 suit E0.1 (squelette vide) et précède E1.1 ; A-2 marqué comme arrêt après acceptation |
| Estimations | ☑ sommes justes (9,0 j, 41 tours ; 10,8 j et 49 avec 20 %). E0.2 en L à 5 tours est tendu (onze charges, deux lectures, moteur de non-rupture, exclusivité) : à surveiller au pilotage, pas un constat |
| Points d'arrêt | ☑ |
| QS-1 | levée, tranchée par le PO le 2026-12-20 |

## Verdict par story

| Story | Verdict | Conditions |
|---|---|---|
| E0.1 | PASS | porte la correction de C-1 si le PO retient l'option recommandée |
| E0.2 | PASS sous conditions | C-1, C-2, C-3, C-7 |
| E1.1 | PASS sous conditions | C-1, C-3, C-4 |
| E1.2 | PASS sous conditions | C-1 |
| E3.1 | PASS sous conditions | C-1, C-3, C-4, C-5 |
| E3.2 | PASS sous conditions | C-1, C-4 |
| E2.1 | PASS sous conditions | C-1, C-3 |
| E4.1 | PASS sous conditions | C-1, C-4 |
| E5.1 | PASS sous conditions | C-1, C-6 |
| E5.2 | PASS | constats faibles F-1, F-2 |
| E6.1 | PASS | constats faibles F-5, F-6 |

## 10. Constats

### Bloquants et majeurs (conditions)

| # | Gravité | Story | Constat | Correction attendue | Renvoyé à |
|---|---|---|---|---|---|
| C-1 | **bloquante** | E0.2, E1.1, E1.2, E2.1, E3.1, E3.2, E4.1, E5.1 | Le gate `mutants` refuse le catalogue : `protege` doit suivre `^(SEC-\d{3}\|R-[\w.-]+\|FR-\d+[\w.-]*\|ADR-\d+\|DoD-\d)$` (`harness/mutants.py`). `FR-E01` (le `E` n'est pas un chiffre) et `NFR-E05` (aucune branche) n'y entrent pas : code 4, `ci.sh` rouge dès E0.2. Touche 22 mutants (`M-FR-E*`, `M-NFR-E05-*`). Les identifiants `M-…` eux-mêmes sont valides | Choix à faire : **(a, recommandé)** E0.1 élargit le motif à `FR-E\d+` et `NFR-E\d+`, avec un cas d'autotest qui prouve le refus d'une forme hors motif ; ou (b) `protege = "R-FR-E01"` etc., sans toucher au harnais. La story qui porte le choix le dit, et le libellé de la convention commune le suit | Scrum Master |
| C-2 | majeure (décision du PO) | E0.2 | Élément 0 de `skills/contrat-api.md` : « à la sortie de BMAD, le dépôt contient un fichier OpenAPI de toutes les routes métier ». Ici, 0.5.0 n'est écrit qu'en E0.2 ; l'architecture § 9.2 le décrit en prose. Ce n'est pas un renvoi au code (pas FAIL), c'est une couverture partielle (CONCERNS). L'architecture validée place ce travail en E0.2, et la release n'a pas de maquette cliquable qui en dépende | Le PO tranche : **(a, recommandé)** dérogation tracée (amendement de l'architecture § 9.1 ou ligne d'arbitrage) : E0.2 tient lieu de contrat écrit en conception, parce qu'elle précède tout code de domaine et qu'aucune maquette n'en dépend ; ou (b) écrire 0.5.0 avant la sortie de BMAD, E0.2 réduite aux types Rust et aux tests | PO, puis architecte |
| C-3 | majeure | E0.2, E1.1, E2.1, E3.1 | Codes de refus non fixés : E1.1 « administrateur initial hors des fondateurs (refusé) », « proposition rejouée sous un autre `message_id` (code fixé par E0.2) », alors qu'E0.2 ne fixe que les quatre codes nouveaux ; E2.1 « personne déjà membre », « qualité déjà close », « mandat déjà ouvert », « mandat dans l'assemblée générale », « mandat inconnu ou déjà clos » ; E3.1 « référence qui ne désigne aucun objet → refus ». Il manque aussi **à quel acte** le refus tombe (proposition ou enregistrement) pour I-7 et I-8 : une décision adoptée qu'aucun enregistrement ne pourra exécuter est possible si la garde n'est qu'à l'enregistrement | Une table « cas → acte → code » dans la convention commune, avec les codes existants de 0.4.0 (`objet_inconnu`, `objet_clos`, `cible_differente`, `sans_titre`…). Si un code manque, il entre dans 0.5.0 **avant** l'acceptation de E0.2 (sinon nouvelle version du contrat) | Scrum Master (architecte si un code manque) |
| C-4 | moyenne | E1.1, E3.1, E3.2, E4.1, E1.2, E2.1 | SEC-014 exige aussi « la portée de l'acte » : seul E1.1 teste `hors_portee`, aucun mutant ne casse la table des portées (une `Voter` qui accepterait `entite:proposer` survivrait). SEC-015 (titre appartenant à l'acteur) n'est testé que pour `Voter` : proposer et surtout constater sous le titre d'autrui ne sont pas testés (I-9 couvre les trois actes) | Dans chaque story d'acte, `@security` « jeton porteur d'une autre portée `entite:*` → `hors_portee` » ; un mutant sur la table des portées (`M-SEC-014-3`) ; en E3.1 et E3.2, « proposer / constater sous le titre d'une autre personne → `sans_titre` » | Scrum Master |
| C-5 | moyenne | E3.1 | E3.1 teste « voter sous un titre clos » et déclare `M-SEC-015-2` (retire « titre ouvert »), mais aucun fait ne clôt un titre avant E2.1 (`MembreRetire`, `MandatClos`) : l'agent doit deviner comment obtenir un titre clos | Choix : déplacer le cas et `M-SEC-015-2` en E2.1 (qui teste déjà « voix après la clôture du mandat ») ; ou dire en E3.1 que l'état est construit par un accesseur de test du domaine, sans fait | Scrum Master |
| C-6 | moyenne | E5.1, E1.2, E2.1, E4.1 | E5.1 peut partir « dès E3.2 », en parallèle de E2.1, E1.2 et E4.1, mais la vue doit projeter `MembreAdmis`, `MembreRetire`, `MandatOuvert`, `MandatClos`, `FormeReecrite` et `PlafondDurci` (le schéma `Entite` porte `close_le`, les versions de forme, le plafond des organes). Aucune de ces trois stories ne dit qu'elle met la vue à jour : la projection de ces faits n'a pas de propriétaire | Choix : E5.1 dépend de E2.1, E1.2 et E4.1 (le chemin critique passe à 9 stories) ; ou chaque story qui ajoute un fait ajoute sa projection à `VueEntites` avec un test, E5.1 posant la vue et les routes | Scrum Master |
| C-7 | moyenne | E0.2 | `M-NFR-E05-1` à `-5` mutent `openapi.yaml` ; joués par tout le gate `contrat`, ils seraient tués par la règle « schémas sans dérive », pas par le test de non-rupture : ils ne prouveraient pas NFR-E05 | Le test de non-rupture vit dans un script à lui, et ces cinq mutants le désignent seul (`script:harness/<nom>.py`) ; ou ils mutent la copie figée et vérifient la détection | Scrum Master |

### Faibles (à corriger en v0.2, sans bloquer)

| # | Story | Constat | Correction attendue |
|---|---|---|---|
| F-1 | E5.2 | `M-SEC-014-2` est « tué par le test du modèle », sans sélection nommée | Nommer le script ou le test (`script:harness/…`) |
| F-2 | E5.2 | `M-SEC-020-3` : « tué par `autotest-journaux.sh` **ou** le test de journal de l'adaptateur » laisse le choix à l'agent | En désigner un |
| F-3 | E0.1 | `M-ADR-022-1` « ajoute un quatrième crate `entite-*` » : il n'est tué que si l'autotest teste ce même nom | Nommer le crate (`entite-postgres`, comme le `@edge`) |
| F-4 | E3.2 | SEC-010 étendu est testé, sans mutant (`skills/cycle-dev.md` : une exigence est tenue quand un de ses mutants est tué) | `M-SEC-010-3` (un abonné qui émet `ResultatConstate`), le catalogue en a deux |
| F-5 | E6.1 | « Couches : aucun code » alors que `@happy` et `@security` sont des tests ; emplacement non dit | Nommer où vivent ces tests et sous quel gate ils tournent |
| F-6 | E6.1 | Le gate `a-confirmer` ne relève que les marquages : une règle au statut « vérifié » sans marquage n'exige aucune ligne, donc le `@negative` ne vaut pas pour elle | Exiger que chaque règle porte un marquage relevé par le gate (aucune n'est adoptée avant le juriste, Q2) |
| F-7 | E2.1, E1.1 | Seul FR-E13 a un mutant d'absence ; les absences de minimum (un fondateur, dernier membre, un administrateur) ne sont tenues que par les `@edge` | Recommandé : mutants d'absence pour FR-E05 et FR-E06 (FR-E01 est au plafond) |
| F-8 | E1.1 | NFR-E02 cite « jeton d'un autre royaume » ; non repris | Ajouter le cas, ou dire qu'il est tenu par l'adaptateur HTTP de la tranche |

### Corrections mécaniques faites dans `04-epics-stories.md`

| # | Correction |
|---|---|
| M-1 | `M-ADR-013-6` renuméroté `M-SEC-021-3` (`cwe = "CWE-20"`) : le catalogue tient déjà `M-ADR-013-1` à `-5`, un sixième rougissait le gate ; SEC-021 (« charges fermées ») est l'exigence que le mutant casse |
| M-2 | E1.2 : NFR-E01 et NFR-E04 ajoutées aux exigences couvertes (la matrice les lui attribue, ses tests les couvrent) |
| M-3 | E4.1 : NFR-E11 ajoutée (matrice ; son `@security` teste la non-régression des plafonds) |
| M-4 | E0.2 : « 56 exemples » (compte de la story 0.2) remplacé par « tous les exemples et contre-exemples existants (108 fichiers au 2026-12-20) » ; exclusivité des charges étendue à celles de 0.4.0, comme l'écrit l'architecture § 9.2 |
| M-5 | E0.2 : bornes de QS-1 reportées dans le `@edge` et les points d'arrêt ; QS-1 marquée tranchée par le PO le 2026-12-20 |
| M-6 | Estimation : « 11 stories … dans la fourchette » rectifié (une de plus que les 6 à 10 du brief ; les 41 tours y restent) |
| M-7 | Section « Corrections du Validateur » ajoutée en tête des stories |

## 11. Recommandations

1. Le PO tranche C-2 (et, s'il le souhaite, la modalité de C-1) ; questions à cocher, option recommandée en premier.
2. Le Scrum Master livre la v0.2 des stories : C-1, C-3 à C-7, puis F-1 à F-8, chaque changement daté.
3. Revalidation courte : elle porte sur les seules conditions. Au PASS, le superviseur valide le passage au pilotage ; les 11 stories passent alors à « Agent IA Ready, attend le pilotage ».

---
**PASS sous conditions** : rebouclage vers le Scrum Master (C-1, C-3 à C-7) et décision du PO (C-2).
Le passage au pilotage attend le PASS.

---

# Revalidation v0.2 (2026-12-20)

*Revalidation courte, adversariale, des seules conditions et constats de la v0.1, contre le code
réel des gates à la tête de `cadrage/os-entite` : `harness/mutants.py` (motif `PROTEGE`,
`SELECTION`, plafond `MAX_PAR_EXIGENCE = 5`, existence des scripts désignés, code 4),
`harness/run-mutants.sh`, `harness/run-contrat.sh`, `harness/contrat-schemas.py`,
`crates/kongruenz-contrat/tests/contrat.rs`, `harness/autotest-tranche.sh`, `harness/mini-depot.sh`,
`harness/autotest.sh`, `harness/run-a-confirmer.sh`, `tests/mutants/catalogue.toml` (119 mutants,
tous attendus tués) et `Refus.code` de `docs/contrat/openapi.yaml` 0.4.0.*

## Verdict global : **PASS**

**Fidelity score : 100/100** (inchangé : 6/6 capacités, 16/16 FR → couches, 16/16 FR → stories,
44/44 classes). Les conditions C-1 à C-7 sont levées ; F-1 à F-8 sont traités. Huit défauts
nouveaux, tous mécaniques, ont été corrigés dans `04-epics-stories.md` (N-1 à N-8, ci-dessous) :
sans eux, trois mutants auraient survécu et un test n'aurait pas pu tourner en grappe. Aucun
constat restant ne bloque. **QS-2 est tranchée par le PO le 2026-12-20** (« aux deux actes », option
déjà appliquée dans la v0.2, table des refus, règle d'acte) : aucune question ouverte. Les 11
stories passent à « Agent IA Ready, attend le pilotage » ; le passage au pilotage reste une
décision du superviseur.

## Levée des conditions, vérifiée contre le code

| # | Levée | Vérification | Verdict |
|---|---|---|---|
| C-1 | E0.1 élargit `PROTEGE` à `FR-E\d{2}` et `NFR-E\d{2}`, autotest `harness/autotest-protege.sh`, mutant `M-R-mutants-protege-1` | Le motif proposé admet `FR-E01` à `FR-E40` et `NFR-E05`, `NFR-E13` ; il refuse `FR-E1`, `NFR-E5`, `NFR-05`, `FR-EX01` (aucune autre branche ne les prend : `R-[\w.-]+` est ancré au début, `FR-\d+` exige un chiffre) ; `R-mutants-protege` entre dans `R-[\w.-]+`. Le mutant (`^.+$`) n'est tué que si l'autotest attend le code 4 sur une forme fausse : c'est son `@negative`. Joué par `script:`, le script s'exécute dans la copie (`KZ_RACINE`) et prend donc le `mutants.py` muté ; il compte ses cas par lignes « ✓ » (convention de `autotest.sh`). Aucun autotest existant ne lit le message d'erreur qui change. Les 119 mutants existants n'utilisent aucune forme touchée | levée |
| C-2 | Dérogation tracée, E0.2 tient lieu de contrat écrit en conception | § « Dérogation » des stories et ligne d'arbitrage du registre (« Dérogation contrat en conception (C-2) », PO, 2026-12-20). E0.2 précède tout code du domaine (E1.1 en dépend). Rien n'est renvoyé au code (ADR-013) | levée (dérogation du PO) |
| C-3 | Table des refus R-1 à R-26, règle d'acte, deux codes ajoutés | Chaque code cité existe dans `Refus.code` 0.4.0 (`jeton_*`, `hors_portee`, `niveau_insuffisant`, `acteur_non_humain`, `nature_non_admise`, `schema_invalide`, `type_inconnu`, `vocabulaire_incompatible`, `objet_inconnu`, `objet_clos`, `conflit_de_version`, `cible_differente`, `signataire_indisponible`) ou parmi les six nouveaux de E0.2 (quatre de l'architecture § 9.2, plus `titre_deja_ouvert` et `organe_inadmis`, consigne du PO « tout code manquant entre dans 0.5.0, ajout seul »). Les précédents invoqués (`ObjetExistant` → `conflit_de_version`, `RevisionHorsForme` → `schema_invalide`) sont ceux du déploiement. Un défaut : R-14 n'était jugée qu'à la proposition alors que la règle d'acte place les gardes d'identifiant neuf aux deux actes (N-5) | levée après N-5 |
| C-4 | `hors_portee` par portée étrangère dans les six stories d'acte ; `M-SEC-014-3` ; SEC-015 pour proposer, constater, enregistrer | E1.1, E1.2, E3.1, E3.2, E2.1, E4.1 portent le cas ; `M-SEC-014-3` est tué par le cas « `entite:proposer` seul sur `Voter` » de E3.1 | levée |
| C-5 | Titre clos et `M-SEC-015-2` déplacés en E2.1 | E2.1 produit `MembreRetire` et `MandatClos` et ajoute la garde « titre ouvert » ; R-11 et R-16 y sont testées ; E3.1 dit pourquoi elle ne le teste pas | levée |
| C-6 | E5.1 projette les onze faits, dépend de E2.1, E1.2, E4.1 | Onze faits comptés (2 de constitution, 4 de composition, `FormeReecrite`, `PlafondDurci`, 3 de décision), plus `executee_a` par tout enregistrement ; champs alignés sur le schéma `Entite` de l'architecture § 9.2 ; chemin critique E0.1 → E0.2 → E1.1 → E3.1 → E3.2 → E2.1 → E4.1 (ou E1.2) → E5.1 → E5.2 : 9 stories, juste | levée |
| C-7 | `harness/contrat-non-rupture.py` seul ; `M-NFR-E05-1` à `-5` le désignent | `SELECTION` admet `script:harness/<nom>.py` ; `mutants.py` refuse un script absent (code 4), et le script est créé par E0.2 dans la même story que ses mutants. Les cinq mutants touchent `openapi.yaml`, que le script compare à la copie figée : ils ne peuvent être tués que par lui. L'empreinte SHA-256 de `openapi.yaml` au tag `tranche-1` égale celle de la tête (0.4.0, `a44e6c70…`). Les cinq mutations couvrent chacune des trois familles de règles du § 9.4 (chemin ; propriété, borne, requis ; énumération, `additionalProperties`) | levée |

| # | Traitement | Verdict |
|---|---|---|
| F-1 | `script:harness/autotest-royaume.py`, créé par E5.2 | traité |
| F-2 | `entite-http::refus_journalise_sans_charge` seul | traité |
| F-3 | `entite-postgres` nommé ; mais le cas manquait à `autotest-tranche.sh` (N-1) | traité après N-1 |
| F-4 | `M-SEC-010-3` ajouté ; mais le test décrit ne pouvait pas le tuer (N-4) | traité après N-4 |
| F-5, F-6 | `harness/regles-nommees.py` joué par `run-a-confirmer.sh`, marquage exigé par règle, `@negative` dans le gate `harnais` | traité |
| F-7 | `M-FR-E05-2`, `M-FR-E06-3` | traité |
| F-8 | Renvoi au vérificateur de la tranche (tests existants vérifiés : `crates/kongruenz-keycloak/src/essais.rs`, `tests/services.rs`) ; le rejeu en grappe était impossible tel qu'écrit (N-6) | traité après N-6 |

## Vérifications demandées

| Point | Résultat |
|---|---|
| Catalogue final sous le gate | ☑ après E0.1. 58 mutants nouveaux recomptés story par story (E0.1 2, E0.2 9, E1.1 7, E1.2 3, E3.1 8, E3.2 5, E2.1 14, E4.1 5, E5.1 3, E5.2 2, E6.1 0), soit 177. Identifiants nouveaux sans collision avec les 119 (`M-SEC-010-1`, `-2`, `M-SEC-012-1` existent ; les nouveaux prennent `-3` et `-2`). Chaque clé `protege` suit le motif élargi. Aucun mutant `M-FR-E*` ni `M-NFR-E*` avant E0.1 |
| Aucune clé au-delà de cinq | ☑ Maxima : FR-E01 5, NFR-E05 5, SEC-018 5 ; SEC-010 3 (2 existants + 1), SEC-012 2 (1 + 1) ; toutes les autres clés nouvelles à 3 ou moins ; aucune clé existante touchée hors SEC-010 et SEC-012 |
| Scripts tueurs | ☑ `autotest-tranche.sh` existe (cas à ajouter, N-1) ; `autotest-protege.sh` (E0.1), `contrat-non-rupture.py` (E0.2), `autotest-royaume.py` (E5.2) sont créés par la story qui déclare leurs mutants ; `regles-nommees.py` (E6.1) ne tue aucun mutant |
| Sélections Rust | ☑ après N-2 : le test de contrat lit `docs/contrat/schemas/`, pas `openapi.yaml` ; les mutants de schéma visent donc la forme autonome, comme le catalogue le fait déjà |
| Table des refus / codes 0.5.0 | ☑ (C-3 ci-dessus) ; l'architecture § 9.2 ne liste encore que quatre codes nouveaux : son amendement (deux lignes) est annoncé par les stories, à faire avant l'acceptation de E0.2, sans autre changement |
| E5.1 et dépendances | ☑ (C-6) |
| Estimation | ☑ juste : 9,50 j et 48 tours (Σ par couche recalculée), réserve 1,90 j et 10 tours, ≈ 11,4 j et ≈ 58 ; écart à la v0.1 de + 0,5 j et + 7 tours, ventilé exactement ; 48 tours, trois au-dessus de la fourchette du brief, écrit |
| QS-2 | **tranchée par le PO le 2026-12-20** : aux deux actes ; déjà appliquée dans la v0.2 |
| Aucune rupture de 0.4.0 | ☑ par construction et par le script C-7 |

## Verdict par story

| Story | Verdict | Note |
|---|---|---|
| E0.1 | PASS | après N-1 |
| E0.2 | PASS | après N-2, N-3 ; tendue à 6 tours (F-10) |
| E1.1 | PASS | — |
| E1.2 | PASS | — |
| E3.1 | PASS | — |
| E3.2 | PASS | après N-4 |
| E2.1 | PASS | après N-5 ; la plus lourde (F-9) |
| E4.1 | PASS | — |
| E5.1 | PASS | — |
| E5.2 | PASS | après N-6 |
| E6.1 | PASS | — |

## Corrections mécaniques faites dans `04-epics-stories.md` (revalidation)

| # | Correction | Pourquoi |
|---|---|---|
| N-1 | E0.1, couches : `harness/autotest-tranche.sh` reçoit deux cas (les trois crates `entite-*` passent ; `entite-postgres` lié rougit « V5 ») | `M-ADR-022-1` désigne ce script ; aucun de ses cas actuels (`intrus-domain`, `associe-intrus`, `deploiement-intrus`) ne lie `entite-postgres` : le mutant survivait, gate rouge (code 1) |
| N-2 | E0.2 : `M-SEC-019-1`, `M-SEC-020-1`, `M-SEC-021-1` portent le fichier `docs/contrat/schemas/Commande.1.json` et leur sélection `kongruenz-contrat` (`::exemples_et_contre_exemples` pour les deux premiers) | Les tests Rust ne lisent que la forme autonome ; une mutation d'`openapi.yaml` n'est vue que par la règle « sans dérive », hors sélection : survivant. Précédent : `M-ADR-019-1` à `-3`, `M-SEC-003-3` |
| N-3 | E0.2, couches : `Entite` et `DecisionOrgane` ajoutés à `RACINES` de `harness/contrat-schemas.py` et au `registre()` de `tests/contrat.rs` | Sans eux, les deux types de lecture n'ont pas de forme autonome et `chaque_schema_a_son_type_et_reciproquement` rougit ; l'agent l'aurait découvert en tâtonnant |
| N-4 | E3.2, `@security` SEC-010 : « seule `ConstaterResultat` produit `ResultatConstate` dans la table commande → fait » | Le test décrit (aucun abonné, aucune nature non humaine) ne voit pas une `Voter` humaine qui produirait `ResultatConstate` : `M-SEC-010-3` survivait |
| N-5 | R-14 : `qualite_id` et `mandat_id` jugés aussi à `AdmettreMembre` / `OuvrirMandat` ; cas ajouté au `@negative` de E2.1 et à ses renvois | La règle d'acte écrite (« gardes de forme, identifiant neuf, jugées aux deux actes ») le dit ; la table et E2.1 ne le portaient pas : deux propositions adoptées réclamant le même identifiant laissaient le code à deviner |
| N-6 | E5.2, `@negative` : jeton signé par une clé étrangère au royaume (forgé par `flux-os.py`, comme au flux 4) au lieu d'un jeton de « l'autre royaume » ; renvois de F-8 alignés (E1.1, levée) | La grappe n'importe qu'un royaume (`royaume-essai.yaml`, `flux-os.sh` : `kongruenz-tranche`) ; en importer un second changerait les secrets, ce que le critère de E5.2 exclut. L'autre royaume reste prouvé par `kongruenz-keycloak` (gate `services`), comme le dit F-8. Réversible ; le PO peut préférer un second royaume en grappe |
| N-7 | Convention « Clé `protege` » : la phrase « chaque mutant nomme sa sélection » rectifiée (nommée quand elle n'est pas le crate du fichier muté) | Elle était fausse : la plupart des mutants de domaine ne la nomment pas, ce qui est admis (le gate rougit sur une sélection qui ne tue pas) |
| N-8 | QS-2 marquée tranchée par le PO le 2026-12-20 ; statut du livrable et section « Corrections du Validateur à la revalidation » | Information du pilote |

## Constats restants (aucun ne bloque)

| # | Story | Constat | Suite |
|---|---|---|---|
| F-9 | E2.1 | 14 mutants, quatre commandes, onze cas de refus en L·6 : la plus lourde. Rien n'y est à deviner | Au pilotage : la scinder (admettre/retirer, ouvrir/clore) si elle dépasse 6 tours |
| F-10 | E0.2 | 6 tours restent tendus (22 noms, 11 charges, 2 lectures, 6 codes, exclusivité, script de non-rupture) ; les cinq mutants ne prouvent qu'une règle par famille du § 9.4 (plafond de cinq) | Recommandé : un cas « ✓ » par règle du § 9.4 dans le script lui-même ; à surveiller au pilotage |
| F-11 | registre | La décision du PO sur C-1 (motif élargi) n'a pas de ligne aux « Arbitrages », celle sur C-2 en a une ; QS-2 non plus | Au pilote : deux lignes d'arbitrage, datées du 2026-12-20 |
| F-12 | architecture | § 9.2 liste quatre codes nouveaux ; les stories en ajoutent deux (consigne du PO) | Amendement de deux lignes avant l'acceptation de E0.2 (A-2) |

---
**PASS** : les 11 stories sont « Agent IA Ready, attend le pilotage ». La sortie de BMAD est une
décision engageante : le superviseur valide le passage à la phase de pilotage.

*Dérivé du Manifeste Maury (CC BY-SA 4.0). Source : [`github.com/gilmry/manifest`](https://github.com/gilmry/manifest).*
