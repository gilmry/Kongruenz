---
livrable: plan de pilotage (phase A bis)
projet: Kongruenz, release « OS d'entité » (l'entité et ses organes, au-dessus de l'OS d'associé)
version: 0.1
date: 2026-12-20
auteur: agent (rôle pilote/roles/pilotage.md, persona chef-de-projet, abaque skills/abaque-cout-capacite.md)
sources:
  - docs/conception/os-entite/04-epics-stories.md v0.2 (11 stories « Agent IA Ready », PASS du Validateur)
  - docs/conception/os-entite/05-validation.md (revalidation v0.2 : PASS ; constats F-9 et F-10)
  - docs/conception/os-entite/03-architecture.md v0.2 ; docs/conception/os-entite/02-prd.md v0.2
  - docs/conception/os-entite/01-product-brief.md § 18 (estimation préliminaire)
  - PROJET.md (registre : arbitrages A1, A2, C-1, C-2, QS-1, QS-2 ; télémétrie de la tranche)
signature_humaine:
  nom: —
  role: PO
  date: —
statut: NON VALIDÉ ; le Gantt et le barreau se signent avant la première vague (registre, « 🔴 En attente »)
---

# Plan de pilotage : release « OS d'entité »

Aucune date : l'axe est le **tour d'agent supervisé** (un cycle rouge, vert, bleu de l'estimation
des stories, revues des gardiens comprises). Le graphe est une hypothèse falsifiable, corrigée dès
qu'un tour réel la contredit. Ce plan ne tranche rien : le barreau, F-9 et F-10 sont des
propositions, la décision est au PO.

## 1. Contraintes qui commandent le plan

| Contrainte | Effet sur le plan |
|---|---|
| Un superviseur, **au plus 4 sous-agents** simultanés | au plus **deux stories en cours** à la fois : deux extracteurs, ou un extracteur et les deux gardiens de l'autre story, ou les gardiens des deux (2 + 2) ; le superviseur tient lui-même le rôle de gate-runner pour ne pas consommer de place |
| Gates lourds (mutants, services, terrain, l5, reconstruction, `ci.sh` complet) sous le verrou commun `~/.cache/gates-lourds.lock`, **2 places**, partagé avec d'autres projets | règle proposée : **la release ne tient qu'une place à la fois** (un gate lourd de la release attend l'autre), l'autre place reste aux voisins ; chaque commande sous `nice -n 19`, `CARGO_BUILD_JOBS=4` |
| Poste de 7 Go ; terrain et livraison exigent 2,5 Go libres | E5.2 seule dans sa vague, aucune autre story en cours pendant `terrain` et `l5` |
| Une branche par story `story/<id>-<slug>`, copie de travail voisine `kongruenz-<slug>` | onze copies au plus, deux vivantes à la fois ; une copie est retirée (avec son `target/`) après la fusion de son bloc ; la première construction d'une copie est froide (durée à relever) |
| Fusion sur `main` **en bloc sur CI verte** (A2), acceptation humaine, rien poussé sans demande du PO | les blocs tombent aux barrières de fin de palier (§ 9) ; entre deux, les branches s'empilent sur la précédente |
| Minutes GitHub payantes | toute la CI se joue en local (`bash harness/ci.sh`, variables des gates lourds) ; rien ne part sur GitHub pendant la release |
| E1.1 dépend de l'**acceptation** de E0.2 (dérogation C-2, noms figés A-2) | la barrière B1 est aussi un geste du PO : sans lui, rien ne passe en V1 |

## 2. WBS (11 stories, aucune non classée)

| Capacité (PRD § 13) | Priorité | Stories | Tours |
|---|---|---|---|
| E0 Le module d'entité existe et est jugé (habilitant) | Must | E0.1 (M·3), E0.2 (L·6) | 9 |
| E1 L'entité et ses organes | Must | E1.1 (L·5), E1.2 (S·2) | 7 |
| E3 La décision d'organe | Must | E3.1 (L·6), E3.2 (M·4) | 10 |
| E2 Membres et mandats | Must | E2.1 (L·6) | 6 |
| E4 Durcir sans affaiblir | Should | E4.1 (M·3) | 3 |
| E5 Lire, prouver, livrer | Must | E5.1 (L·5), E5.2 (L·5) | 10 |
| E6 Règles nommées | Should | E6.1 (M·3) | 3 |
| Transverses | — | doc vivante (portée par E1.1, E3.2, E4.1, E5.1) ; inventaire `a-confirmer` (chaque story) ; réserve d'émergence 20 % | 10 (réserve) |
| **Total** | | **11 stories** | **48 (58 avec la réserve)** |

## 3. Dépendances déclarées (raisons reprises des stories)

| Story | Dépend de | Parce que |
|---|---|---|
| E0.1 | — | première story ; élargit le motif `protege` (C-1) dont dépend tout mutant `M-FR-E*` ou `M-NFR-E*` |
| E0.2 | E0.1 | ses mutants `M-NFR-E05-*` ne sont admis qu'une fois le motif élargi |
| E1.1 | E0.1, E0.2 (acceptée) | contrat écrit en conception avant tout code du domaine (C-2) ; noms figés à l'acceptation (A-2) |
| E3.1 | E1.1 | les titres (qualités des fondateurs, mandats initiaux) naissent de la constitution |
| E3.2 | E3.1 | on ne constate que le résultat d'une décision proposée et votée |
| E2.1 | E3.2 | l'enregistrement cite une décision close et adoptée (QP2) |
| E1.2 | E2.1 | garde I-13 commune (décision adoptée enregistrée) |
| E4.1 | E2.1 | garde I-13 commune |
| E5.1 | E1.1, E3.2, E2.1, E1.2, E4.1 | la vue projette les onze faits, dont ceux de E2.1, E1.2 et E4.1 (C-6) |
| E6.1 | E0.1 | sans dépendance de code ; ses renvois aux tests `@edge` (E1.1, E2.1, E3.2) sont complets au plus tard avant E5.2 |
| E5.2 | toutes | livraison et test de vérité, en dernier |

**Conflit de fichiers, pas dépendance.** E1.2 et E4.1 écrivent chacune une ligne de la table des
actes (`entite-domain/src/regles.rs`), l'agrégat `Entite` et le catalogue des mutants. En parallèle,
la seconde finie se rebase sur la première avant son bleu ; le conflit attendu tient à quelques
lignes (« changer une règle, c'est changer une ligne », architecture § 2.3).

**Écart à l'ordre du Scrum Master.** Les stories placent E6.1 en vague 0, en parallèle de E0.2.
Le plan la place en V3, en parallèle de E5.1 : ses renvois aux tests `@edge` s'écrivent alors une
seule fois, sur des tests qui existent ; E0.2, tendue (F-10) et sur le chemin critique, garde toute
l'attention du superviseur ; et E0.1 comme E6.1 touchent `harness/autotest.sh`, qu'on évite ainsi
d'éditer en parallèle. Coût : nul sur le chemin critique (E6.1 tient dans l'ombre de E5.1).

## 4. Gantt en tours d'agent

```
tour (x10)  .........1.........2.........3.........4...
E0.1  M·3   ###
E0.2  L·6      ######
E1.1  L·5            #####
E3.1  L·6                 ######
E3.2  M·4                       ####
E2.1  L·6                           ######
E4.1  M·3                                 ###
E1.2  S·2                                 ##
E5.1  L·5                                    #####
E6.1  M·3                                    ###
E5.2  L·5                                         #####
barrières     |     |              |        |    |    |
              B0    B1             B2       B3   B4   B5
```

| Story | Tours | Voie | Vague | Sur le chemin critique |
|---|---|---|---|---|
| E0.1 | 1–3 | 1 | V0 | oui |
| E0.2 | 4–9 | 1 | V0 | oui |
| E1.1 | 10–14 | 1 | V1 | oui |
| E3.1 | 15–20 | 1 | V1 | oui |
| E3.2 | 21–24 | 1 | V1 | oui |
| E2.1 | 25–30 | 1 | V2 | oui |
| E4.1 | 31–33 | 1 | V2 | oui |
| E1.2 | 31–32 | 2 | V2 | non (marge 1 tour) |
| E5.1 | 34–38 | 1 | V3 | oui |
| E6.1 | 34–36 | 2 | V3 | non (marge 2 tours) |
| E5.2 | 39–43 | 1 | V4 | oui |

**Chemin critique** : E0.1 → E0.2 → E1.1 → E3.1 → E3.2 → E2.1 → E4.1 → E5.1 → E5.2, **9 stories,
43 tours** sur 48. Le parallélisme ne gagne que 5 tours (10 %) : la release est une chaîne. Deux
fenêtres seulement portent deux stories (tours 31–33 et 34–36) ; le plafond de 4 sous-agents n'y est
atteint qu'au pire (gardiens de l'une pendant que l'autre a ses deux gardiens).

## 5. Vagues et barrières

Une barrière = les gates à rejouer, verts, avant la vague suivante. Pendant une story, `mutants`
tourne avec `MUTANTS_BASE=<base de la branche>` (fichiers changés seuls) ; à chaque barrière, le
catalogue entier.

| Vague | Stories | Tours (horloge) | Barrière de sortie : gates à rejouer |
|---|---|---|---|
| **V0 Habilitant** | E0.1 → E0.2 | 1–9 | **B0** (après E0.1, interne) : `verify`, `lint`, `unit`, `harnais` (`autotest-protege.sh`, deux cas d'`autotest-tranche.sh`), `mutants` complet (121 attendus). **B1** : `contrat` (non-rupture contre la copie figée de 0.4.0, une ligne « ✓ » par règle du § 9.4), `unit`, `lint`, `verify`, `doc-vivante`, `a-confirmer`, `mutants` complet (130 attendus), `bash harness/ci.sh` complet ; puis **acceptation de E0.2 par le PO** (gel des 22 noms et du flux `entite.entite`, A-2) |
| **V1 Entité et décision** | E1.1 → E3.1 → E3.2 | 10–24 | **B2** : `unit`, `lint`, `verify`, `contrat` (relu, inchangé), `doc-vivante` (flux 1, 2, 3, 4, 6), `a-confirmer`, `mutants` complet, `bash harness/ci.sh` complet |
| **V2 Membres, forme, plafond** | E2.1, puis E1.2 ∥ E4.1 | 25–33 | **B3** : les onze faits existent ; `ci.sh` complet sur la tête rebasée (E4.1 sur E1.2), `doc-vivante` (flux 5), `mutants` complet ; non-régression de l'associé et du déploiement (NFR-E11) |
| **V3 Lecture et règles** | E5.1 ∥ E6.1 | 34–38 | **B4** : `KZ_SERVICES=1 bash harness/ci.sh` (vue reconstruite et chaîne vérifiée contre PostgreSQL éphémère), `plancher` (aucune migration, NFR-E12), `contrat`, `doc-vivante` (flux 7), `a-confirmer` (avec `regles-nommees.py`), `harnais` |
| **V4 Livraison** | E5.2 | 39–43 | **B5** : `KZ_SERVICES=1 KONGRUENZ_TERRAIN=1 bash harness/ci.sh` (dont `terrain` et `l5`), `plancher`, `rendu` (à l'identique), `harnais` (`autotest-royaume.py`), `mutants` complet (177 attendus), `bash <foyer>/pilote/gates/ci-complet.sh .` ; proposé en plus : `KONGRUENZ_RECONSTRUCTION=1` une fois (≈ 43 min mesurées à la tranche), puisque la reconstruction relit désormais des faits de l'entité. Avant la levée : 2,5 Go libres ; relever ou détruire la grappe livrée demande l'accord du PO |

**Revues des gardiens au bleu.** Pas de regroupement par vague, sauf pour E1.2 et E4.1 (même table
des actes, une revue au bleu des deux après le rebase, avant B3) ; la raison s'écrit au registre
le moment venu. La fin du rouge ne se regroupe jamais.

## 6. Répartition des rôles par story

Le superviseur tient le **gate-runner** (lit les codes de sortie, tient le verrou, écrit le
registre) ; chaque story reçoit un **extracteur-couche** (sous-agent) dans l'ordre des couches ;
les **gardiens de tags** (sous-agents, contexte frais) relisent à la fin du rouge (testing engineer
pour `@negative` et `@edge`, architecte sécurité pour `@security`) puis au bleu (testing engineer,
AppSec) ; `@happy` est une question posée au PO, non bloquante.

| Story | Branche · copie voisine | Part de | Extracteur-couche (couches) | Gardiens (fin du rouge · bleu) | Gate-runner : gates de clôture (lourds sous verrou) |
|---|---|---|---|---|---|
| E0.1 | `story/E0.1-squelette-entite` · `kongruenz-squelette-entite` | tête signée de `cadrage/os-entite` | CI (harnais, `mutants.py`), assemblage | testing engineer, architecte sécurité · testing engineer, AppSec | verify, lint, unit, harnais, **mutants** |
| E0.2 | `story/E0.2-contrat-050` · `kongruenz-contrat-050` | E0.1 | contrat, forme autonome, types de transport, bras sans effet | idem | contrat, unit, lint, verify, doc-vivante, a-confirmer, **mutants**, **ci.sh** |
| E1.1 | `story/E1.1-constituer` · `kongruenz-constituer` | bloc 1 sur `main` | domaine → cas d'usage → `entite-http`, pont au binaire | idem | unit, lint, verify, contrat, doc-vivante, **mutants** |
| E3.1 | `story/E3.1-proposer-voter` · `kongruenz-proposer-voter` | E1.1 | domaine → cas d'usage → adaptateur | idem | unit, lint, verify, contrat, **mutants** |
| E3.2 | `story/E3.2-constater-clore` · `kongruenz-constater-clore` | E3.1 | domaine → cas d'usage → adaptateur | idem | unit, lint, verify, doc-vivante, **mutants**, **ci.sh** (B2) |
| E2.1 | `story/E2.1-membres-mandats` · `kongruenz-membres-mandats` | E3.2 | domaine → cas d'usage → adaptateur | idem | unit, lint, verify, **mutants** |
| E1.2 | `story/E1.2-forme` · `kongruenz-forme` | E2.1 | domaine → cas d'usage → adaptateur | idem (bleu commun avec E4.1) | unit, lint, verify, **mutants** |
| E4.1 | `story/E4.1-plafond` · `kongruenz-plafond` | E2.1, rebasée sur E1.2 | domaine → cas d'usage → adaptateur | idem (bleu commun avec E1.2) | unit, lint, verify, doc-vivante, **mutants**, **ci.sh** (B3) |
| E5.1 | `story/E5.1-vue-entite` · `kongruenz-vue-entite` | E4.1 | cas d'usage → adaptateurs (`associe-http`, pont de lecture) → services | idem | unit, contrat, plancher, doc-vivante, **services**, **mutants**, **ci.sh** (B4) |
| E6.1 | `story/E6.1-regles-nommees` · `kongruenz-regles-nommees` | E4.1 | documentation du domaine, script du harnais | idem | a-confirmer, unit, harnais |
| E5.2 | `story/E5.2-livraison-entite` · `kongruenz-livraison-entite` | bloc 2 sur `main` (option B) | IaC et harnais (royaume, `flux-os.py`, `livrer-local.sh`), test de journal ; persona d'appui platform engineer | idem | **terrain**, **l5**, plancher, rendu, harnais, **mutants**, **ci.sh** complet (B5) |

**Occupation des sous-agents.** Hors des deux fenêtres parallèles : un extracteur, ou deux gardiens.
Tours 31–33 et 34–36 : au plus 4. Personne d'autre n'est nécessaire : ni Nexus Integration Team, ni
RTE (§ 8).

## 7. Coût

Formule de l'abaque : `stories × tours × coût_tour + (jours ÷ ratio_supervision) × coût_pair_jour`.

| Poste | Valeur | Statut |
|---|---|---|
| Tours d'agent (cycles rouge, vert, bleu, gardiens compris) | **48** ; 58 avec la réserve de 20 % | estimé par les stories v0.2 |
| Horloge, axe du Gantt | **43 tours** (chemin critique) ; 48 en série | calculé ici |
| Supervision (abaque, S = 0,5 j, M = 0,75 j, L = 1 j) | 9,5 j de story ; **8,25 j** sur le chemin critique (E1.2 et E6.1 dans l'ombre) ; 11,4 j avec la réserve | `ratio_supervision` effectif ≈ 1,1 (48 ÷ 43) : le Gantt ne justifie pas un second pair |
| Temps du PO (relecture et arbitrage) | signature du plan ; 11 questions `@happy` ; acceptation de E0.2 (B1) ; une acceptation par palier (§ 9) ; arrêts éventuels (aucun prévu) | brief : 2 à 4 j, hypothèse à valider ; tenable si la relecture se fait aux barrières ; mesuré à B1 |
| Coût modèle | négligeable devant la supervision (abaque § 1) | tokens jamais relevés à la tranche (colonne « — ») |
| Gates lourds | `l5` ≈ 20 min, `reconstruction` ≈ 43 min (mesurés à la tranche) ; `mutants` complet et `services` non chronométrés | à relever dès B0 ; l'attente du verrou dépend des voisins |

**Comparaison à la cible du brief (§ 18).** Le brief annonce 6 à 10 stories et 25 à 45 cycles, en
hypothèse, la cible de challenge restant à fixer par le PO. Le plan donne 11 stories et **48 tours,
3 au-dessus** de la fourchette (+ 7 %), 58 avec la réserve (+ 29 %). L'horloge (43 tours) tient
dans la fourchette, de même que le palier 1 de l'option recommandée (43 tours). Le dépassement vient
des conditions du Validateur, qui ont fermé des cas qu'un agent aurait dû deviner : il se paie en
tours, pas en stories. Proposition : fixer la cible à **48 tours**, avec une alerte au registre
quand la réserve dépasse la moitié (53).

**Recalage.** La colonne « Tours » de la tranche relève 1 ou 2 par story, contre 3 à 6 cycles
estimés : elle compte des lancements de sous-agent, pas des cycles. Pour cette release, chaque
clôture de story relève au registre : cycles (commits rouge, vert, bleu), lancements de
sous-agent, renvois au rouge des gardiens, durée des gates lourds et attente du verrou. Le Gantt se
réévalue à B1, puis à chaque barrière.

## 8. Cadre de delivery : Scrum maintenu (ADR-017)

La clause de révision d'ADR-017 (un second agent supervisé en parallèle) est atteinte depuis la
tranche. Le Gantt de cette release ne la rend pas opérante : une équipe, un PO, un dépôt, un
superviseur, au plus deux stories en cours sur deux fenêtres courtes, et l'intégration se réduit à
un rebase dans la même table des actes. Nexus n'aurait rien à intégrer, SAFe rien à aligner.
**Proposition** : garder Scrum (une vague = un sprint, la barrière = la revue de sprint sur
preuve) ; l'architecte solution note dans ADR-017 que la clause a été examinée pour cette release,
si le PO le valide.

## 9. Paliers de livraison (barreaux de la release)

Trois découpages, du recommandé au moins recommandé. Aucun ne change une story ni une dépendance.

| | **Option B (recommandée) : tout sauf la grappe, puis la grappe** | Option A : par épopées | Option C : un seul palier |
|---|---|---|---|
| Palier 1 | E0.1 → E5.1 et E6.1 (10 stories, V0 à V3) : 43 tours, 38 d'horloge ; fermé par B4 (`services`) | E0.1, E0.2, E1.1, E3.1, E3.2, E2.1, E1.2 (7 stories) : 32 tours, 32 d'horloge | les 11 stories : 48 tours, 43 d'horloge |
| Palier 2 | E5.2 seule : 5 tours ; fermé par B5 (`terrain`, `l5`) | E4.1, E6.1, E5.1, E5.2 : 16 tours, 13 d'horloge | — |
| Horloge totale | 43 tours | 45 tours (E1.2 et E4.1 ne sont plus en parallèle) | 43 tours |
| Blocs fusionnés (A2) | B1 (cadrage + V0), B4, B5 | B1, fin du palier 1, B5 | B1, B5 |
| Ce que le PO accepte au palier 1 | les onze faits, la vue de l'entité reconstruite au redémarrage et la chaîne vérifiée contre une vraie base : tout ce qui se prouve sans grappe | les commandes de l'entité, de la décision et des membres, **sans lecture** : les deux routes `GET` du contrat 0.5.0 sont déclarées mais pas servies | rien avant la fin |
| Risque | la grappe concentrée dans 5 tours isolés | contrat 0.5.0 sur `main` avec des routes non servies ; parallélisme perdu | un incident de grappe (mémoire, verrou, k3s) bloque l'acceptation de tout le domaine |

**Raison de la recommandation.** L'option B ferme le palier 1 sur un produit cohérent et prouvé
sans grappe (le gate `services` contre PostgreSQL éphémère suffit), à 43 tours, dans la fourchette
du brief. Tout ce qui pèse sur le poste (7 Go, 2,5 Go libres, verrou partagé, relevée de la grappe
livrée sous accord du PO) tient dans un palier 2 de 5 tours, planifiable quand le poste est libre ;
un aléa de grappe n'empêche pas d'accepter le domaine. L'option A livre plus tôt (32 tours) mais
laisse sur `main` un contrat qui déclare des routes que personne ne sert, et perd 2 tours
d'horloge.

## 10. Constats F-9 et F-10 : propositions (non tranchées)

| Constat | Option recommandée | Alternative | Raison |
|---|---|---|---|
| **F-9** : E2.1, la plus lourde (14 mutants, quatre commandes, onze refus, L·6) | **Ne pas scinder d'avance** ; scinder en cours de route sur un déclencheur mesurable : fin du rouge non atteinte au tour 3 de la story, ou second « RENVOI AU ROUGE » d'un gardien. La coupe est alors E2.1a « admettre, retirer » (porte la garde I-13 et le titre clos) et E2.1b « ouvrir, clore un mandat » (dépend de E2.1a) ; la partie verte se ferme telle quelle | scinder dès maintenant en E2.1a (≈ 4 tours) et E2.1b (≈ 3 tours) : E2.1b passe en parallèle de E1.2 et E4.1, chemin critique 41 tours au lieu de 43, mais un tour de plus au total, un retour au Scrum Master et une revalidation, et trois stories sur la même table des actes à la fois | le gain (2 tours d'horloge) est dans le bruit de l'estimation ; la règle du Validateur (« si elle dépasse 6 tours ») se mesure en fabrication sans rouvrir la conception |
| **F-10** : E0.2 tendue à 6 tours (22 noms, 11 charges, 2 lectures, 6 codes, exclusivité, script de non-rupture) | **Ne pas scinder** ; appliquer la recommandation du Validateur (une ligne « ✓ » par règle du § 9.4 dans le script lui-même, au-delà des cinq mutants) ; flécher jusqu'à 2 tours de la réserve d'émergence sur E0.2 ; alerte si la fin du rouge n'est pas atteinte au tour 3 | scinder en E0.2a (schémas, exemples, types, exclusivité) et E0.2b (copie figée, script de non-rupture, mutants `M-NFR-E05-*`) en parallèle de E1.1 : 2 à 3 tours d'horloge gagnés, mais le gel des noms (A-2) glisse à l'acceptation de E0.2b, et un rouge de non-rupture (arrêt A-4) découvert pendant E1.1 lui ferait reprendre du code | E0.2 est la barrière de toute la release : une seule acceptation, un seul gel, avant tout code du domaine (C-2) |

## 11. Points d'arrêt prévus pendant la fabrication

Aucun n'est prévu par l'architecture (§ 14). Toute story s'arrête et remonte au registre (deux
options) si : la non-rupture contre 0.4.0 rougit ; une migration apparaît ; une dépendance hors
ADR-016 est nécessaire ; une règle de droit semble requise ; un nom figé par E0.2 doit changer
(A-2) ; la grappe livrée doit être relevée ou détruite (E5.2).

## 12. Ce que le PO signe

1. Le palier (option B, A ou C) ;
2. le Gantt (§ 4, § 5), dont le placement de E6.1 en V3 et la règle « une place du verrou » ;
3. les suites de F-9 et F-10 ;
4. la cible de challenge (proposée : 48 tours) ;
5. le maintien de Scrum (§ 8).

