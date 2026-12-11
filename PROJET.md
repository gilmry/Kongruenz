<!--
  Registre d'état Foyer — SOURCE DE VÉRITÉ PARTAGÉE (PO ↔ dev).
  Copier ce gabarit à la racine du projet (RETROFIT.md / RELEASE.md / PROJET.md).
  Tout agent LE LIT avant d'agir et LE MET À JOUR à chaque étape conclusive.
  Markdown volontairement lisible : le PO (ChatGPT/Qwen) doit le comprendre sans outil.
-->
# État Foyer — Kongruenz, première tranche verticale

- **Porte active** : `nouveau` (Q0 tranché par le PO le 2026-12-10)
- **Parcours** : `pilote/journeys/nouveau-projet.md`
- **Archétype** : stateful api-first (défaut annoncé : audit chaîné persisté, contrats = schémas de messages, pas de front propre, cockpit existant en lecture seule)
- **Niveau CyFun® visé** : Essential (défaut : la tranche consigne des décisions d'associés, même fictives)
- **Substrat d'exécution** : runtime local (cargo, docker, k3d, kubectl, helm, flux présents, sonde du 2026-12-10). Mémoire visible du poste de sonde : 7 Go, inférieure à la machine de 16 Go visée — à confirmer sur les deux machines d'associé
- **Kit d'origine** : à écrire en phase B (seed : squelette Kongruenz `43db7e7` ; référence de harnais : kit-actix)
- **Démarré le** : 2026-12-10
- **Dernière mise à jour** : 2026-12-10 (par : pilote Foyer, agent)

## En-tête machine

<!-- Lu par le portefeuille du cockpit (ADR-007 de kit-actix, point 2) : une clé par ligne, des
     valeurs de forme fermée, « — » tant que rien n'est renseigné. Il résume le reste du registre et
     se met à jour dans le même commit que lui. Jamais de texte libre, de nom ni de secret ici :
     une valeur hors forme est ignorée par le cockpit.
       portes                  liste séparée par des virgules : nouveau, retrofit, release,
                               exploitation, export, decommissionnement
       phase                   l'identifiant de la phase courante (A, B, C, L, E1bis, 2…)
       gates-rouges            noms des gates bloquants rouges, séparés par des virgules, ou « aucun »
       rouge-depuis            date du premier de ces rouges
       version                 version en service ; version-precedente : celle du retour arrière
       precedente-sur-serveur  oui | non : la version précédente est-elle encore sur le serveur ?
       budget-erreur           restant | epuise (SLO de la phase E0, skills/fiabilite-sre.md)
       echeance-vulnerabilite  la plus proche échéance de correctif (plan de gestion des vulnérabilités)
       echeance-export         la plus proche échéance d'une demande ouverte du bloc « Exports »
       echeance-destruction    l'échéance de destruction de l'archive légale (bloc « Cycle de vie »)
       kit-origine             « kit-<nom> @ <commit Foyer> », comme la ligne « Kit d'origine » ; le
                               cockpit compare le journal EVOLUTIONS.md du projet à celui du kit
     Les dates en AAAA-MM-JJ. -->

```foyer-etat
portes: nouveau
phase: A
gates-rouges: —
rouge-depuis: —
version: —
version-precedente: —
precedente-sur-serveur: —
budget-erreur: —
echeance-vulnerabilite: —
echeance-export: —
echeance-destruction: —
kit-origine: —
```

## Répartition des rôles

| Rôle | Qui | Depuis |
|---|---|---|
| **PO** (tranche les modalités, valide sur preuve, signe) | Gilles | 2026-12-10 |
| **Dev** (exécute, assemble la preuve, ne tranche jamais) | agent (pilote Foyer) | 2026-12-10 |

<!-- Deux chapeaux sur une même personne : la séparation reste ÉCRITE. Un arbitrage se pose en 🔴
     avec sa preuve AVANT d'être tranché, même quand celui qui pose et celui qui tranche sont le même. -->

## Gantt / vagues

- **Gantt** : <chemin du document signé> (signé le AAAA-MM-JJ par <nom>)
- **Vague courante** : <n> · **barrière** : <story habilitante qui doit fermer avant la suivante>
- **Branches ouvertes** : <liste, une par story en cours>
- **Barreau** : Scrum | Nexus | SAFe (ADR <n>)

## Position courante

- **Phase / étape** : Phase A · conception BMAD · étape 5 (validateur) · PASS 100/100 en v0.2, signatures du PO attendues (PRD, architecture, stories, validation)
- **Prochaine action attendue** : le PO signe les v0.2 et autorise la sortie de BMAD ; ensuite pilotage (A bis : WBS, Gantt, coût, proposition de barreau)
- **Rôle à jouer** : `pilote/roles/conception-bmad.md`

## Gates (dernier statut)

| Gate | Statut | Quand | Commande |
|---|---|---|---|
| plancher (secrets · SBOM · conteneur · migrations si stateful) | 🟢/🔴/⚪ | | cf. `pilote/gates/README.md` |
| caractérisation (rétrofit) | 🟢/🔴/⚪ | | |
| verify structurel | 🟢/🔴/⚪ | | |
| contrat (anti-drift) | 🟢/🔴/⚪ | | |
| tests 4 couches | 🟢/🔴/⚪ | | |
| E2E (correctness) | 🟢/🔴/⚪ | | |
| deploiement (répétition locale, si hébergement infogéré) | 🟢/🔴/⚪ | | |
| régression visuelle (si D2) | 🟢/🔴/⚪ | | |
| doc vivante (preuve de valeur) | 🟢/🔴/⚪ | | non bloquant |
| jalon (SAST · SCA · qualité) | n findings | | rapport, non bloquant, trié en gate review |

**Dernière gate review** : AAAA-MM-JJ · autoévaluation CyFun : seuils atteints oui / non, n écarts (`skills/conformite.md` §2quater)

## Périmètres / backlog

<!-- rétrofit : un périmètre par ligne ; nouveau/release : une story « Agent IA Ready » par ligne -->

| Périmètre / story | État | Couches vertes | Bascule | Commit / ADR | Tours | Tokens | Wall-clock |
|---|---|---|---|---|---|---|---|
| <ex. periods> | migré | D/A/Ad/C/F1/F2 | n°2 ✅ | `retrofit(periods): …` | <n> | <k> | <h> |

<!-- Télémétrie : relevée à la clôture de chaque story. Sans elle, le CSI n'a rien à recaler et les
     priors [caler] de l'abaque ne se resserrent jamais (gilmry/foyer#10). -->

## Cible de déploiement

<!-- Où livrer quand les gates sont verts (phase L des parcours, rôle pilote/roles/deployeur-heberge.md).
     Le pilote demande la cible UNE fois, l'inscrit ici, et ne redemande plus (pilote/parcours.md).
     SÉCURITÉ : ce registre est commité. Ni jeton, ni mot de passe, ni nom de compte ici, pas même
     dans un chemin (/home/<compte>/…) ou dans une adresse qui le contient. Ce qui identifie le
     compte vit dans `.foyer/cible.env`, fichier local IGNORÉ par git (`git check-ignore` le prouve
     avant qu'on y écrive) ; le jeton d'API reste dans le `.env` du projet, ignoré lui aussi. -->

- **Cible** : pas encore demandée (la tranche tourne sur un cluster k3d local d'associé ; la question sera posée une fois avant la phase L)
- **Hébergeur** : <nom de l'hébergeur et de l'offre>
- **Alias SSH** : `<alias>`  <!-- un alias du ~/.ssh/config du poste, qui ne reprend pas le nom du compte -->
- **Référence du site** : <identifiant du site chez l'hébergeur> | créé par le script
- **Adresse publique** : `https://<adresse>` | voir `.foyer/cible.env` si elle contient le nom du compte
- **Dossier d'instance** : `<instance>`  <!-- le nom seul, sans le chemin du compte -->
- **Compte** : voir `.foyer/cible.env` (local, ignoré par git)  <!-- jamais écrit ici -->
- **Version en service** : <version ou tag> · commit `<sha>` · depuis le AAAA-MM-JJ  <!-- vide tant que rien n'est livré : c'est ce qui aiguille le rôle entre premier déploiement et redéploiement -->
- **Version précédente** : <version ou tag> · commit `<sha>`  <!-- celle que le retour arrière remet -->

### Livraisons

| Le | Version · commit | Migration de schéma ? | Smoke public (un passage) | Issue | Si échec : sa sortie (étape, code de sortie, ligne d'échec) |
|---|---|---|---|---|---|
| AAAA-MM-JJ | <version> · `<sha>` | non / oui (arbitrage ✅ ADR <n>) | 🟢/🔴 | en service / retour arrière vers <version> | |

<!-- Jamais la sortie brute d'un script ou d'un smoke : elle peut porter un secret. L'étape en cause,
     le code de sortie et la ligne d'échec, relue et sans valeur de variable, suffisent ; le détail
     reste sur le poste. -->

## Signaux

<!-- Sources déclarées en E0 : seules elles sont routées (pilote/signaux.md, règle 1). Un signal
     d'une autre source remonte au PO. Jamais le texte du signal s'il porte des données
     personnelles : une référence (numéro d'issue, identifiant d'avis) suffit. -->

- **Sources déclarées** : alertes <…> · avis de sécurité <…> · issues <…> · demandes de droits <…> · gate review <cadence>
- **Instances automatiques** (cockpit, `pilote/signaux.md` règle 5) : non | oui, plafond 1  <!-- plus de 1 seulement si chaque instance travaille sur sa branche -->
- **Personne de garde par persona** : voir le tableau des astreintes du cockpit  <!-- jamais un nom de compte ici -->

| Le | Type | Source | Référence | Porte · phase | Persona · skill | État |
|---|---|---|---|---|---|---|
| AAAA-MM-JJ | <ex. avis de sécurité> | <source déclarée> | <id> | exploitation · E1bis | mainteneur sécurité · correctif-securite | en cours / en attente (rang) / traité |

## Reprises du kit

<!-- Phase K de la porte release, ou E1bis pour un correctif 🔒 (pilote/kit-depuis.sh). Une ligne par
     ligne de sa sortie ; une entrée refusée garde sa raison et ne revient pas. -->

| Le | Depuis → vers (commits Foyer) | Type | Entrée ou fichier | Décision | Raison |
|---|---|---|---|---|---|
| AAAA-MM-JJ | <origine> → <commit> | correctif-kit / cassant / facultatif / socle / socle-projet | <titre ou chemin> | repris / adapté / refusé / sorti du socle (ADR) | <une phrase> |

## Exports

| Ouverte le | Demande | Référence (sans donnée personnelle) | Échéance | Gate `export` | Remis et accusé le |
|---|---|---|---|---|---|
| AAAA-MM-JJ | accès / portabilité / réversibilité / effacement | <id> | AAAA-MM-JJ | 🟢/🔴 | AAAA-MM-JJ |

## Cycle de vie

- **Portes passées** : <ex. nouveau (AAAA-MM-JJ → AAAA-MM-JJ), exploitation depuis AAAA-MM-JJ>
- **Date de fin** : — | AAAA-MM-JJ (arbitrage ✅ ADR <n>)
- **Archive légale** : — | empreinte `<sha256>` · échéance de destruction AAAA-MM-JJ · rappel tenu par <rôle>  <!-- jamais la clé d'archive, jamais le nom de ses détenteurs -->
- **Registre clos le** : —

## Promotions

| Branche | Preuve complète (gate `promotion`) | Minutes d'arbitrage | Diff ouvert ? (pourquoi) | Décision | Le |
|---|---|---|---|---|---|
| <branche> | 🟢/🔴 | <min> | non / oui : <raison> | promue / renvoyée | AAAA-MM-JJ |

<!-- Relevé de l'arbitre de promotion (pilote/roles/arbitre-de-promotion.md). Chaque « oui » dans
     la colonne diff est un échec de la preuve, pas de l'arbitre (gilmry/foyer#7). -->

## Arbitrages

### 🔴 En attente (l'humain doit trancher une MODALITÉ)

<!-- Une entrée par point irréversible atteint. L'agent NE tranche PAS. -->
- **Point** : <ex. bascule n°2 — frontend D2 périmètre `medecins`>
  - **Preuve jointe** : <E2E vert + régression visuelle verte 3 rôles + …>
  - **Question de modalité** : <ex. lance-t-on l'écran îlots maintenant ? quels parcours critiques ? rollback ?>
  - **Options présentées** : <A / B / C>

### ✅ Tranchés

| Point | Décision (modalité) | Par | Le | ADR |
|---|---|---|---|---|
| | | | | |

## Journal (chronologie courte)

- 2026-12-10 — Pilote lancé depuis la lettre de mission (Foyer `d62fccd` sur main) ; Q0 = nouveau ; registre créé.
- 2026-12-10 — Analyste : product-brief v0.1 depuis la lettre et les deux RFC (révision 9) ; R1 ouvert (le cockpit ne lit pas de fait d'audit).
- 2026-12-10 — PO : brief validé ; R1 « cockpit est un produit foyer » → contrat de vue côté Kongruenz, proposition à l'humain côté cockpit (lecture à confirmer). PM : PRD v0.1.
- 2026-12-10 — PO : PRD validé. Architecte : architecture v0.1, `docs/contrat/openapi.yaml`, ADR-011 à 016 proposés, plan de vulnérabilités.
- 2026-12-11 — PO : ADR-011 event sourcing, ADR-014 OCI local, ADR-015 main + stories, ADR-016 accepté avec actix-web au lieu d'axum.
- 2026-12-11 — PO : architecture et plan de vulnérabilités signés, ADR-012 et 013 acceptés. Scrum Master : 27 stories, ≈ 26 j, ≈ 115 cycles.
- 2026-12-11 — PO : stories signées. Validateur : CONCERNS, 97/100 ; I-1 bloquante (DoD 2, refus d'un événement non signé à la réception).
- 2026-12-11 — PO : port de révocation (I-2), rebouclage autorisé. PRD, architecture, contrat, stories en v0.2 (story 1.10, 28 stories, ≈ 27 j). Validateur : PASS 100/100.

## Points « à confirmer » (lettre de mission, critère 9)

| Point | Source attendue | État |
|---|---|---|
| Kustomize pour l'infrastructure, Helm pour l'applicatif, déjà tracé dans Sluis | ADR de Sluis | à confirmer |
| Verrouillage d'objets du stockage de preuves (Garage) | documentation Garage | à confirmer |
| Procédure de restauration d'OpenBao | documentation OpenBao | à confirmer |
| Procédure d'archivage et de restauration de CloudNativePG | documentation CNPG | à confirmer |
| Glossaire du domaine (SARL, régime SCOP, CAE) | Légifrance, fédérations, ACI ; validation juriste ou fédération | à confirmer |
| Tenue de la tranche sur la machine de 16 Go (poste de sonde : 7 Go visibles) | mesure sur les deux machines | à confirmer |
