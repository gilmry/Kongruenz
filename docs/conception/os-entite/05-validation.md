---
livrable: validation
projet: Kongruenz, OS d'entité (l'entité et ses organes), au-dessus de l'OS d'associé
persona: 05-validateur (BMAD, TOGAF phase F)
version: 0.1
date: 2026-12-20
redige_par: agent (rôle conception-bmad, persona 05-validateur)
entree:
  - docs/conception/os-entite/01-product-brief.md v0.2 (validé par le PO, Q1 à Q10)
  - docs/conception/os-entite/02-prd.md v0.2 (validé par le PO, QP1 à QP6)
  - docs/conception/os-entite/03-architecture.md v0.2 (validée par le PO, QA-1 à QA-5 ; A-2, A-3, A-5)
  - docs/adr/ADR-022-os-entite-un-agregat-en-event-sourcing.md (accepté)
  - docs/conception/os-entite/04-epics-stories.md v0.1 (Scrum Master), jugé
  - harness/mutants.py et tests/mutants/catalogue.toml (gate `mutants` réel)
porte: release « OS d'entité », phase A
signature_humaine:
  nom: —
  role: PO
  date: —
statut: PROPOSÉ, attend le rebouclage du Scrum Master (v0.2) et la décision du PO sur C-2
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

*Dérivé du Manifeste Maury (CC BY-SA 4.0). Source : [`github.com/gilmry/manifest`](https://github.com/gilmry/manifest).*
