---
livrable: plan de pilotage (phase A bis)
projet: Kongruenz, première tranche verticale
version: 0.1
date: 2026-12-11
auteur: agent (rôle pilote/roles/pilotage.md, persona chef-de-projet)
sources: docs/conception/04-epics-stories.md v0.2, docs/conception/01-product-brief.md §18
signature_humaine: "Gilles (PO), 2026-12-12 : « plan et barreau signés »"
  nom: —
  role: PO
  date: —
statut: NON VALIDÉ, en attente de signature du PO (le Gantt et le barreau se signent avant la première vague)
---

# Plan de pilotage : Kongruenz, première tranche

Aucune date : l'axe est la **passe d'agent supervisée**. Le graphe de dépendances est une
hypothèse falsifiable, corrigée dès qu'une passe réelle la contredit.

## 1. Contrainte qui commande le plan

- **Un agent, un superviseur.** Décision du PO (2026-12-08) : pas de sous-agents, les personas
  sont joués en séquence. `ratio_supervision = 1` : une story en cours à la fois, une branche de
  story ouverte à la fois (ADR-015).
- **Machine de travail** : 7 Go de mémoire vive, disque système à 142 Go pour un plafond de
  149 Go. Le terrain (épopée 4) tire des images : OpenBao, Keycloak, CloudNativePG, Garage, Flux,
  k3s. Le parallélisme n'est donc pas le sujet ; **l'ordre** l'est.

## 2. WBS (28 stories, aucune non classée)

| Capacité (brief §7) | Stories |
|---|---|
| Socle de fabrication (gates, contrat) | 0.1, 0.2, 0.3 |
| Prouver / vérifier | 1.1, 1.2, 1.3, 1.4, 1.7, 1.9 |
| Émettre / publier | 1.5, 2.3 |
| Habiliter (jetons, plafond, révocation) | 1.6, 1.8, 1.10 |
| Escalader (rôle d'associé) | 2.1, 2.2 |
| Lire | 3.1, 3.2 |
| Reconstruire (terrain) | 4.1, 4.2, 4.3, 4.4, 4.5, 4.6, 4.7 |
| Transverses | T.1, T.2, T.3 |

## 3. Dépendances déclarées (chacune avec sa raison)

| Story | Dépend de | Parce que |
|---|---|---|
| 0.2 | 0.1 | le harnais de contrat est un gate, il s'inscrit dans `harness/ci.sh` |
| 0.3 | 0.1 | le binaire naît sous les gates (fmt, clippy, deny) |
| 1.1 | 0.3 | l'enveloppe vit dans le crate domaine que 0.3 crée |
| 1.2 | 1.1 | les vocabulaires typent le champ `vocabulaire` de l'enveloppe |
| 1.3 | 1.1 | `hash_entree` couvre les champs de l'enveloppe complétée |
| 1.4 | 1.3 | on ne rejoue qu'une chaîne qui existe |
| 1.5 | 1.1, 1.3 | le bus transporte des enveloppes et ne publie qu'un `FaitAudite` (I-1) |
| 1.6 | 1.1 | le gestionnaire lit `jeton_id` et `nature_acteur` dans l'enveloppe |
| 1.7 | 1.3, 1.5 | implémente le port d'audit et `messages_traites` dans la même transaction |
| 1.8 | 1.6 | implémente le port de vérification de jetons défini en 1.6 |
| 1.9 | 1.3 | implémente le port `Signataire` défini en 1.3 |
| 1.10 | 1.6, 1.8 | la révocation s'interroge après la vérification du jeton |
| 2.1 | 1.2, 1.5, 1.6 | commandes d'associé : charges fermées, bus, habilitations |
| 2.2 | 2.1 | un conflit porte sur une proposition |
| 2.3 | 0.2, 2.1 | l'adaptateur HTTP sert le contrat et appelle les cas d'usage |
| 3.1 | 1.4, 1.7 | la projection vérifie les signatures et lit le magasin d'audit |
| 3.2 | 3.1 | la proposition au cockpit décrit le contrat de vue que 3.1 fixe |
| 4.1 | 0.1 | le test de politique réseau est un gate |
| 4.2 | 4.1, 0.3 | le chart déploie l'image du binaire sur le terrain cloisonné |
| 4.3 | 4.1 | OpenBao et Keycloak vivent dans l'espace de noms confiance |
| 4.4 | 4.1 | CNPG et Garage vivent dans l'espace de noms données |
| 4.5 | 1.8, 1.9, 1.10, 2.2, 2.3, 3.1, 4.2, 4.3, 4.4 | le bout en bout rejoue les cinq flux contre les vraies briques |
| 4.6 | 4.5 | on ne reconstruit et ne restaure qu'un terrain qui a tourné |
| 4.7 | 4.5 | on cherche secrets et données personnelles dans les journaux réels |
| T.1 | 4.5 | les scénarios se lient aux tests que 4.5 rejoue |
| T.2 | — | continue ; clôturée après 4.6 (DoD 9) |
| T.3 | — | indépendante du code ; doit rendre avant 2.2 (escalade ADCON à confirmer, I-3) |

## 4. Vagues, barrières, passes

Une passe = une story fermée (gates verts, PR locale acceptée par le PO sur `main`, ADR-015).

> **Amendement retenu par défaut (mandat du PO du 2026-12-11, `/goal`)** : pendant l'exécution autonome, une passe se ferme sur ses gates verts, sur sa branche `story/<n>-<slug>` empilée sur la précédente ; l'acceptation du PO et la fusion sur `main` viennent ensuite, story par story ou en bloc (registre, arbitrage A2). Rien n'est poussé.

| Vague | Passes | Stories (ordre) | Barrière de sortie |
|---|---|---|---|
| V0 Harnais | 1–3 | 0.1, 0.2, 0.3 | **0.1 et 0.2** : rien ne s'écrit avant que les gates et le harnais de contrat tournent |
| V1 Domaine | 4–9 | 1.1, 1.2, 1.3, 1.4, 1.6, 1.5 | **1.3** (chaîne et port de signature) : tout le reste en hérite |
| V2 Recherche | 10 | T.3 | rendu de T.3 avant 2.2 (escalade) |
| V3 Adaptateurs | 11–15 | 1.7, 1.9, 1.8, 1.10, 3.1 | **1.7** (magasin d'audit, idempotence en base) |
| V4 Associé | 16–19 | 2.1, 2.2, 2.3, 3.2 | contrat servi par actix-web, 0.2 vert |
| V5 Terrain | 20–23 | 4.1, 4.2, 4.3, 4.4 | **4.1** : si les politiques réseau ne bloquent pas sous k3d, arrêt et arbitrage ; contrôle disque avant chaque tirage d'images |
| V6 Bout en bout | 24–28 | 4.5, 4.7, 4.6, T.1, T.2 | **4.5** ; DoD 7 sur 32 et 16 Go non prouvable ici (7 Go), reste marqué |

Ordre justifié : le domaine (sans infrastructure) avance avant le terrain, qui coûte en disque et
en mémoire ; on ne tire les images qu'une fois le binaire prêt à y être déployé.

Points d'arrêt prévus (lettre de mission) : prérequis « à confirmer » de 1.9, 1.10, 4.1, 4.4, 4.6 ;
toute nouvelle dépendance hors ADR-016.

## 5. Coût

Formule de l'abaque : `stories × tours × coût_tour + (jours ÷ ratio_supervision) × coût_pair_jour`.

| Poste | Valeur | Statut |
|---|---|---|
| Cycles rouge/vert/bleu | ≈ 119 (99 + 20 d'émergence) | estimé par les stories |
| Tours d'agent | 360 à 600 (3 à 5 tours par cycle) | `[hypothèse à valider]`, dans la fourchette du brief §18 (300–600) |
| Temps superviseur | ≈ 27 j-pair ÷ 1 = ≈ 27 j de supervision au plus ; le brief prévoyait 4 à 8 j | **écart** : voir ci-dessous |
| Coût modèle | négligeable devant le superviseur (abaque) | `[caler]` après V0 |

**Écart avec le brief.** Les tailles S/M/L de l'abaque sont des jours d'horloge d'un pair qui
suit une story de près. Le brief §18 parle de 4 à 8 jours de supervision effective. Les deux
se concilient si le PO ne relit qu'aux barrières et aux PR, pas à chaque cycle. **Mesure** : la
supervision réelle de V0 est consignée au registre et recale la suite. La target de challenge
du brief reste à fixer par le PO.

## 6. Proposition de barreau : Scrum (ADR-017, proposé)

Le Gantt montre une équipe (un agent, un PO), un seul flux de branches, aucune intégration entre
équipes : **Scrum** suffit. Nexus n'a rien à intégrer, SAFe rien à aligner. Le sprint est une
vague ; la revue de sprint est la barrière, sur preuve (gates, quatre classes de tests).
Réviser le barreau si une seconde équipe ou un second agent supervisé apparaît.
