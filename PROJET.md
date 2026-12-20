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
- **Kit d'origine** : aucun kit copié ; squelette Kongruenz `43db7e7` gardé, harnais taillé sur les noms de gates de kit-actix @ `2644700` (B0, défaut retenu le 2026-12-12 sous le mandat du 2026-12-11)
- **Démarré le** : 2026-12-10
- **Dernière mise à jour** : 2026-12-20 (par : pilotage, agent, porte `release` « OS d'entité » · phase A bis)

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
portes: release
phase: Abis
gates-rouges: aucun
rouge-depuis: —
version: —
version-precedente: —
precedente-sur-serveur: —
budget-erreur: —
echeance-vulnerabilite: 2027-01-11
echeance-export: —
echeance-destruction: —
kit-origine: —
```

## Répartition des rôles

| Rôle | Qui | Depuis |
|---|---|---|
| **PO** (tranche les modalités, valide sur preuve, signe) | Gilles | 2026-12-10 |
| **Dev** (exécute, assemble la preuve, ne tranche jamais) | agent (pilote Foyer) | 2026-12-10 |

### Release OS d'entité (proposée le 2026-12-20, attend la validation du Gantt)

| Chapeau | Qui | Depuis | Quand |
|---|---|---|---|
| **PO** : signe le plan et le palier, relit `@happy` (une question par story), accepte E0.2 (gel des noms, A-2) et chaque palier | PO | 2026-12-20 | barrière B1, fins de palier |
| **Superviseur** : tient le Gantt, le verrou des gates lourds (une place sur deux), le registre ; joue le **gate-runner** | agent (pilote Foyer) | 2026-12-20 | chaque story, chaque barrière |
| **Extracteur-couche** : une story, dans l'ordre des couches, sur sa branche `story/<id>-<slug>` et sa copie `kongruenz-<slug>` | sous-agent, un par story | à la signature du Gantt | au plus deux en cours (tours 31–36) |
| **Gardien de tags**, fin du rouge : testing engineer (`@negative`, `@edge`), architecte sécurité (`@security`) | sous-agents à contexte frais | à la signature du Gantt | chaque story ; jamais regroupé |
| **Gardien de tags**, au bleu : testing engineer, AppSec | sous-agents à contexte frais | à la signature du Gantt | chaque story ; E1.2 et E4.1 relues ensemble avant B3 |

Plafond : 4 sous-agents simultanés sous le superviseur ; détail par story : `docs/pilotage/plan-os-entite.md` § 6.

<!-- Deux chapeaux sur une même personne : la séparation reste ÉCRITE. Un arbitrage se pose en 🔴
     avec sa preuve AVANT d'être tranché, même quand celui qui pose et celui qui tranche sont le même. -->

## Gantt / vagues

### Release OS d'entité

- **Gantt** : `docs/pilotage/plan-os-entite.md` v0.1 (en attente de signature) ; axe en tours d'agent : 48 tours, 43 d'horloge (chemin critique E0.1 → E0.2 → E1.1 → E3.1 → E3.2 → E2.1 → E4.1 → E5.1 → E5.2), 58 avec la réserve
- **Vagues** : V0 Habilitant (E0.1 → E0.2, tours 1–9) · V1 Entité et décision (E1.1 → E3.1 → E3.2, 10–24) · V2 Membres, forme, plafond (E2.1, puis E1.2 ∥ E4.1, 25–33) · V3 Lecture et règles (E5.1 ∥ E6.1, 34–38) · V4 Livraison (E5.2, 39–43)
- **Vague courante** : V0 (pas commencée) · **barrière** : B0 (fin de E0.1, motif `protege` élargi), puis B1 (contrat 0.5.0, `ci.sh` complet, acceptation de E0.2 par le PO)
- **Branches ouvertes** : aucune story ; `cadrage/os-entite` (conception et plan, non fusionnée)
- **Palier** : à choisir (options B recommandée, A, C ; « 🔴 En attente »)
- **Barreau de delivery** : Scrum maintenu proposé (ADR-017, clause de révision examinée pour la release)

### Tranche (porte `nouveau`, close au tag `tranche-1`)

- **Gantt** : docs/pilotage/plan.md (signé, A1)
- **Vague courante** : close
- **Barreau** : Scrum (ADR-017, accepté)

## Position courante

- **Phase / étape** : porte `release` « OS d'entité », phase A bis (pilotage : `docs/pilotage/plan-os-entite.md`, attend le choix du palier et la signature du Gantt). Avant : phase A (conception BMAD : brief, PRD, architecture validés le 2026-12-20 ; Scrum Master puis Validateur). Porte `nouveau` : D close le 2026-12-20 (tag `tranche-1`). Historique : D (clôture de la tranche) ouverte le 2026-12-20 : les 16 stories acceptées par le PO ; le tag de clôture attend `bash harness/ci.sh` 🟢 sur `main`, donc la fusion du correctif des images (`correctif/images-2026-12-20`, gosu retiré). Avant : C · stories 0.1 à 0.3, épopées 1 et 2 (en partie), 3.1, 3.2, T.1 à T.3, 4.1 à 4.7, 4.5b et D.1 sur `main` ; 4.6 close le 2026-12-14 (reconstruction depuis un poste sans grappe prouvée, gate `reconstruction`)
- **Mandat** : `/goal` du PO (2026-12-11) « terminer le projet, options par défaut les plus proches de la vision » ; fusion sur `main` en bloc sur CI verte (A2) ; `main` poussé le 2026-12-14 à la demande du PO.
- **Branches** : au 2026-12-14, toutes les branches de Kongruenz fusionnées sur `main` et poussées ; côté Sluis, L.4 et L.4b sur leurs branches poussées, non fusionnées. Le 2026-12-16 : `story/L5-bout-en-bout` (Kongruenz, depuis `main` `c90dbdd`) et `story/L5-jeton-renouvele` (Sluis, depuis `main` `69872b0`), locales, ni poussées ni fusionnées.
- **Prochaine action attendue** : release OS d'entité : le PO choisit le palier et signe le Gantt (« 🔴 En attente ») ; ensuite E0.1 sur `story/E0.1-squelette-entite`. Tranche (fait le 2026-12-20) : fusionner sous A2 la branche `correctif/images-2026-12-20` (signal du 2026-12-20, `cb6ec7f` et le registre ; CI complète verte, rien poussé) : gosu retiré du gate migrations par l'image dérivée (décision du PO du 2026-12-20), l'échéance du 2026-12-26 tombe ; première échéance des constats datés : 2027-01-11. Décisions C-7a (relivraison du site de Taginy reconstruit), C-7b (OpenBao 2.7.4) et C-7c (Carnet, dépôt `rmm`) dans `docs/pilotage/attente-plancher.md`. k3s v1.37.4+k3s1 est la publication stable depuis le 2026-12-16 (même empreinte) : rien à relivrer pour elle. Restent de C-6 : CNPG PostgreSQL (C-6b), Dockerfile de Carnet (C-6c, avec C-7c). L5-3 (`kubectl`, geste root du PO) ; puis M.2.
- **Rôle à jouer** : attente du PO (pilotage) ; puis `pilote/roles/extracteur-couche.md` (cycle-dev) sur E0.1, gardiens de tags à la fin du rouge et au bleu, gate-runner à chaque story

## Gates (dernier statut)

| Gate | Statut | Quand | Commande |
|---|---|---|---|
| plancher (secrets · deny · SBOM · images · migrations) | 🟢 | 2026-12-20 `cb6ec7f` (branche `correctif/images-2026-12-20`) | `bash harness/run-plancher.sh` ; rouge le 2026-12-20 sur `main` `82af51d` (images seules, signal du 2026-12-20) ; vert sur la branche : 17 images sans faille critique ou haute corrigeable hors exception, 63 constats datés, premier échu le 2027-01-11 ; migrations rejouées sur l'image dérivée sans gosu (`kongruenz/plancher-pg:plancher`) |
| verify structurel | 🟢 | 2026-12-13 `fd08e1d` | `bash harness/verify.sh` |
| lint (clippy -D warnings) | 🟢 | 2026-12-13 `fd08e1d` | `bash harness/run-lint.sh` |
| tests (unit) | 🟢 | 2026-12-13 `fd08e1d` | `bash harness/run-tests.sh` |
| mutants (119 déclarés, 119 tués) | 🟢 | 2026-12-20, `ci.sh` sur `3f39738` (branche `correctif/images-2026-12-20`, M-03b-gosu-1) | `bash harness/run-mutants.sh` |
| harnais (les gates savent rougir) | 🟢 | 2026-12-20, `ci.sh` sur `3f39738` (autotest-plancher : image absente du poste → rouge) ; avant : 2026-12-16 sur `cc6adf1` (L.5) | `bash harness/autotest.sh` ; `bash harness/ci.sh` complet vert sur `cc6adf1` (verify, plancher, lint, unit, contrat, doc-vivante, mutants, rendu 568, harnais, a-confirmer ; services non joué), scripts identiques jusqu'à la tête de `story/L5-bout-en-bout` |
| ci-complet (Foyer) | 🟢 | 2026-12-16 (L.5) | `bash <foyer>/pilote/gates/ci-complet.sh .` (13 gates bloquants rejoués par `ci.sh`) |
| rendu (terrain) | 🟢 | 2026-12-12 | 155 vérifications, sur `story/4-terrain` |
| terrain (k3d levé) | 🟢 | 2026-12-17 `3a8f54a` | grappe éphémère `kongruenz-terrain` sur k3s v1.37.4+k3s1 (préversion), levée et détruite par le gate, la grappe livrée arrêtée pendant ce temps (poste de 7 Go) : refus par défaut, OpenBao, Keycloak, Garage, archive et sauvegarde de base hors grappe, OS à son empreinte, flux 1 à 5, révocation (A-14), A-9, journaux propres ; `KONGRUENZ_TERRAIN=1` |
| doc-vivante | 🟢 | 2026-12-13 `fd08e1d` | cinq flux liés, dans `ci.sh` depuis le 2026-12-12 |
| contrat (anti-drift) | 🟢 | 2026-12-15 `c00787d` (L.5) | `bash harness/run-contrat.sh` ; mutants M-ADR-013-1/2 tués ; exemple `Verification/valide-deploiement-autorisee.json` (fiche n° 26), lu par `make contrat-kongruenz` de Sluis (9 tests) |
| l5 (Sluis Lite de bout en bout, grappe livrée) | 🟢 | 2026-12-17 `3a8f54a` | `bash harness/run-l5.sh` (`KONGRUENZ_TERRAIN=1` dans `ci.sh`), contre la grappe livrée relevée sur k3s v1.37.4+k3s1 : Carnet @ `3a8f54a` demandée par l'agent, autorisée par personne-fictive-1 (refusée sans la portée), appliquée par `sluis executer-demande` (demande `6b2b209a-…`, empreinte épinglée `sha256:26db60e4…`, pile `0.1.0-g3a8f54a8551d`), chaîne rejouée intacte (3 entrées) ; commit sans étiquette → `revision_introuvable` (demande `bfd52f59-…`), source gardée hors de `dev`, dernier artefact en place ; retour au vert (demande `44710be6-…`). Binaire `sluis` construit depuis `main` de Sluis (`bd16003`, `KZ_SLUIS_BIN`). Le contrôle « publication sans déploiement » est sans force ici : la grappe neuve suivait `dev`, qui portait déjà l'artefact du même commit `3a8f54a` (livré par le harnais juste avant) |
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
| 0.1 Harnais de gates et `AGENTS.md` | fait, **accepté par le PO le 2026-12-20** | CI | — | `29b8dab` (`story/0.1-harnais`) | 1 | — | — |
| 0.1b Retrait des modules d'exemple (demande du PO) | fait, **accepté par le PO le 2026-12-20** | CI | — | `story/0.1b-epuration` | 1 | — | — |
| 0.2 Harnais de contrat (ADR-013) : schémas tirés d'openapi.yaml, 56 exemples, crate `kongruenz-contrat` | fait, **accepté par le PO le 2026-12-20** | CI | — | `story/0.2-contrat` | 1 | — | — |
| 0.3 Binaire de la tranche et squelette `modules/associe` | fait, **accepté par le PO le 2026-12-20** | CI | — | `story/0.3-associe` | 1 | — | — |
| 3.2 Proposition côté cockpit (R1) | acceptée par le PO (2026-12-12) ; application dans Foyer par l'humain | CI | — | `story/3.2-proposition-cockpit` | 1 | — | — |
| T.3 Recherche de domaine sourcée | glossaire proposé partiel (4 règles, ACI et CPE), non validé ; A12 | — | — | `story/T3-recherche-domaine` | 1 | — | — |
| T.1 Documentation vivante | gate posé, scénarios à lier (`@test:a-lier`) après les épopées 1 et 2 | — | — | `story/T1-doc-vivante` | 1 | — | — |
| 4.1 Cluster k3d et terrain cloisonné (DoD 3) | fait, **accepté par le PO le 2026-12-20** ; DoD 3 prouvé pour les flux entre espaces de noms, réserve A-7 (origine poste) | CI terrain | — | `story/4-terrain` (copie `kongruenz-terrain`) | 1 | — | — |
| 4.2 Socle Helm, chart de l'OS, arborescence fractale (DoD 4) | fait, **accepté par le PO le 2026-12-20** ; 36 instances rendues, socle à version précise | CI rendu | — | `story/4-terrain` | 2 | — | — |
| 4.3, 4.4 Briques de confiance et de données | faites, **acceptées par le PO le 2026-12-20** ; sur `main` depuis le 2026-12-12 (images corrigées au scan Trivy, exceptions datées) | CI terrain | — | `story/4-terrain` | 2 | — | — |
| 4.5 L'OS dans la grappe, de bout en bout | faite en partie, **acceptée par le PO le 2026-12-20** : image (Containerfile, distroless, non racine, sans shell) construite depuis les fichiers suivis, analysée par le plancher avec sa nomenclature, déployée par Flux à son empreinte ; santé et refus de jetons (flux 4, sans écho) prouvés dans la grappe ; **flux 1, 2, 3, 5 et A-9 non prouvés** : le binaire de `main` branche des ports absents (E-1) ; p95 1,4 à 1,8 ms, OS 1 Mio ; livraison locale `harness/livrer-local.sh` ; arrêts E-1 à E-6 (`docs/pilotage/attente-4.5.md`) | CI terrain | — | `story/4.5-os-grappe` | 1 | — | — |
| 4.5b L'OS branché sur ses adaptateurs, flux rejoués dans la grappe | fait, **accepté par le PO le 2026-12-20** : binaire branché sur os-pg (rôle applicatif), OpenBao transit et Keycloak ; `/pret` 200 ; flux 1 à 5, révocation (A-14) et A-9 prouvés par HTTP contre l'OS livré (`kongruenz-livre`) et dans le gate `terrain` ; arrêts E-7 à E-14 appliqués par défaut, à relire par le PO (`docs/pilotage/attente-4.5.md`) | CI complète (plancher, verify, lint, unit, contrat, services, rendu, doc-vivante, a-confirmer, mutants 86/86, harnais, terrain) | — | `story/4.5b-flux-grappe` | 1 | — | — |
| 4.7 Ni secret ni donnée personnelle dans les journaux et les métriques (FR-034, DoD 8) | fait, **accepté par le PO le 2026-12-20** : `harness/journaux-propres.sh` après le parcours complet, dans le gate `terrain` et la livraison ; grappe neuve du gate : 16 journaux, 79 valeurs, 5 formes, rien trouvé ; `kongruenz-livre` : 27 journaux, 111 valeurs, rien trouvé ; charge marquée refusée sans écho (400) ; clés de nommage exclues (identifiants de clé, noms de rôle et de base) ; `@negative` (secret semé → gate secrets rouge) déjà tenu par le plancher ; `@security` métriques : seul l'exportateur de os-pg existe (aucune trace OpenTelemetry dans la tranche) | CI de la branche (plancher, lint, unit, contrat, rendu, mutants 89/89, harnais, terrain) | — | `story/4.7-journaux-propres` | 1 | — | — |
| D.1 Déploiements d'essai Taginy et Carnet | EN-COURS : livrées par Flux dans `kongruenz-livre` (4.5), données fictives, laissées levées. Taginy `0e856aec5fdb04d56ad9d07c19a2153c2d67ff8b` → http://127.0.0.1:31090 ; Carnet `3a043fb4654962262ab2ecf26b94bf3bd05c9cb2` → http://127.0.0.1:31091 (port-forward du poste). Smoke du 2026-12-12 vert : santé 200, accueil HTML, empreinte du pod = empreinte du plancher, Taginy sur son bucket Garage, cloisonnement vu depuis l'API de Taginy. Points D-1 à D-16 : `docs/pilotage/attente-d1.md` | CI rendu, plancher ; `applications` hors CI | — | `story/D1-taginy-carnet` | 1 | — | — |
| 4.6 Reconstruction et restauration (FR-033, DoD 7) | fait, **accepté par le PO le 2026-12-20** ; DoD 7 « attend la preuve des associés » (16 et 32 Go) : Garage de sauvegarde hors de la grappe (ADR-020), une génération par base, kit de reprise ; `livrer-local.sh --preuve`, `--reconstruire [--instant]`, `--relire` ; gate `reconstruction` vert (2570 s, trois levées) : g2 restaurée au dernier segment, 11 entrées pour 11 consignées, A relue intacte par l'OS ; g3 restaurée depuis g2 à l'instant de B, 22 pour 22, C absente ; OpenBao restauré avant la base, scellé par l'instantané puis ouvert par les parts du kit ; ce qui n'est pas prouvé : la perte du poste lui-même (jusqu'à M.2) | verify, lint, unit, contrat, rendu (mutation : sortie vers les sauvegardes élargie à Internet), plancher, mutants 92/92 (M-FR-033-1 à 3), harnais, terrain, reconstruction | — | `story/4.6-reconstruction`, ADR-020 | 1 | — | — |
| L.1 Sluis Lite : types et contrat du déploiement consenti (contrat 0.3.0) | fait, fusionné le 2026-12-12 (`54e70be`) ; points L1-2 à L1-8 appliqués par défaut, à relire (`docs/pilotage/attente-l1.md`) | gates de la tranche | — | ADR-019 (accepté le 2026-12-12) | 1 | — | — |
| L.2 Sluis Lite : domaine et cas d'usage du déploiement | fait, fusionné le 2026-12-14, **accepté par le PO le 2026-12-20** : agrégat `Demande` (Demandee → Autorisee → Appliquee ou Echouee) par une table unique des actes ; un agent ou une personne demande, seule une personne autorise la cible identique, une autre que le demandeur (L2-1), à la portée de l'environnement ; seul l'exécutant (service) rend compte, après autorisation ; bout en bout sur adaptateurs mémoire, chaîne `deploiement.demande` intacte (3 entrées) ; non lié au binaire (V5, L.3) ; points L2-1 à L2-9 appliqués par défaut, à relire (`docs/pilotage/attente-l2.md`) ; non prouvé : autorisations concurrentes, révocation sur ce service | verify, lint, unit, contrat, a-confirmer, doc-vivante (10 scénarios), mutants 98/98 (6 nouveaux), cargo-deny, cargo-audit | — | ADR-019, ADR-010 | 1 | — | — |
| L.3 Sluis Lite : adaptateur, branchement au binaire et règle V5 élargie | fait, fusionné le 2026-12-14, **accepté par le PO le 2026-12-20** : commandes `deploiement.demande.*` aiguillées sur leur type par `POST /v1/commandes` (port `ModuleCommandes`, crate `deploiement-http`), mêmes jeton Keycloak, signature OpenBao et magasin d'audit PostgreSQL que l'associé ; vérification de chaîne `deploiement.demande` prouvée contre PostgreSQL ; jetons machine agent et exécutant déclarés aux royaumes de dev (la grappe livrée ne les verra qu'à sa prochaine relevée, E-9) ; V5 : `deploiement-domain`, `-application`, `-http` ; contrat inchangé (0.3.0) ; points L3-1 à L3-9 (`docs/pilotage/attente-l3.md`), **L3-7 à trancher avant L.4** ; non prouvé en grappe | verify, lint, unit, contrat, a-confirmer, doc-vivante (13), rendu, services (21), plancher, harnais, mutants 101/101 | — | ADR-019 | 1 | — | — |
| L.3b Sluis Lite : contrat 0.4.0, vue des demandes et codes de refus du déploiement | fait, fusionné le 2026-12-14, **accepté par le PO le 2026-12-20** : `GET /v1/deploiements/{demande_id}` (état, cible demandée, cible, version et hachage du fait `Autorisee` signé, chaîne de la demande), vue vérifiée (signature, chaînage) et reconstruite au démarrage ; codes `nature_non_admise`, `meme_demandeur` (403), `non_autorisee`, `cible_differente` (422, était 400) ; L3-8 : la vue de l'associé ignore les faits du déploiement, `PageFaits.chaine` ne couvre plus que l'associé (plus de signal d'ensemble d'une chaîne de déploiement rompue : à prévoir au cockpit) ; points L3b-1 à L3b-6 (`docs/pilotage/attente-l3b.md`) ; non prouvé en grappe | verify, lint, unit, contrat, a-confirmer, doc-vivante (21), rendu, services (21), plancher, harnais, mutants 108/108 | — | ADR-019, ADR-013 | 1 | — | — |
| L.4 Sluis Lite : exécutant abonné, côté Sluis | fait, **fusionné sur `main` de Sluis le 2026-12-14** (`762c9cc`) ; fait dans le dépôt Sluis local, branche `story/L4-executant-sluis-lite` (`955fa8d`, depuis `adr/047-sluis-lite`), rien de poussé ni fusionné, **accepté par le PO le 2026-12-20** : `sluis executer-demande <demande_id>` lit la vue 0.4.0 avec son jeton machine, n'agit que sur `autorisee`, vérifie la chaîne et que l'autorisation en est la dernière entrée, prend la cible signée, juge le dépôt (ADR-034) et le substrat, réconcilie par un port (`kubectl`, `GitRepository`), rend `ConstaterApplication` ou `ConstaterEchec` ; contrat de Kongruenz lu dans le dépôt voisin (`make contrat-kongruenz`, 9 tests), pas recopié ; points L4-1 à L4-11 (`docs/bmad/attente-l4.md` de Sluis) ; **bloquants pour L.5** : contrat v2 du dépôt cible (les dépôts `deploiement/` sont refusés `depot_non_conforme`) et épinglage d'un `OCIRepository`| `make ci` de Sluis (606 tests, gitleaks), rejoué par le superviseur | — | ADR-019, Sluis ADR-047 | 1 | — | — |
| L.4b Sluis Lite (côté Sluis) : contrat v2 du dépôt cible (ADR-048 de Sluis, proposé) et épinglage d'un `OCIRepository` | fait, **fusionné sur `main` de Sluis le 2026-12-14** (`762c9cc`), ADR-048 accepté par le PO ; fait dans le dépôt Sluis local, branche `story/L4b-contrat-v2-oci` (`d65036f`), rien de poussé ; Kongruenz réel jugé **conforme v2** (0 écart) ; l'exécutant épingle `spec.ref.digest` d'un `OCIRepository` dont l'origine est le commit autorisé ; points L4b-1 à L4b-13 (`docs/bmad/attente-l4b.md` de Sluis) ; **à trancher avant L.5** : signature d'ADR-048 (irréversible une fois signé) et écart à Sluis ADR-047 § 4 (le harnais ne pousse que l'étiquette `dev` : fenêtre où Flux applique ce que porte `dev`)| `make ci` de Sluis, `make contrat-kongruenz`, `make depot-kongruenz`, rejoués par le superviseur | — | Sluis ADR-034, ADR-047, ADR-048 ; ADR-014 | 1 | — | — |
| L.4c Étiquette par commit des artefacts OCI | faite, **fusionnée le 2026-12-15** sur `main` de Kongruenz (`6dd7133`, CI complète verte) et de Sluis (`69872b0`), rien de poussé : `publier_artefact` (`harness/commun.sh`) pousse une révision propre sous l'étiquette de son commit (40 hexadécimaux), puis étiquette ce même artefact `dev` ; une révision `-modifie` ou sans commit n'est poussée que sous `dev`. `terrain-lever.sh` suffixe désormais `-modifie` comme `livrer-applications.sh` (L4b-5). Prouvé contre un registre jetable (`registry:2`, Flux v2.10.2) : l'étiquette du commit garde l'artefact propre quand `dev` suit une poussée modifiée. Limite gardée : un même commit repoussé (secrets régénérés) remplace l'artefact de son étiquette. Côté Sluis (accord du PO du 2026-12-15) : branche locale `story/L4c-epingler-etiquette-commit` (`7fc7cc1`), non poussée : en `oci`, l'exécutant vise d'abord `spec.ref.tag: <commit>` en levant l'empreinte dans le même correctif (la source ne revient jamais à `dev`), la suite est inchangée ; ADR-048 reçoit une précision du 2026-12-15, la forme du contrat v2 ne change pas ; L4b-5 tranché | verify, autotest-etiquette, mutants M-L4c-1 à 3 ; Sluis : `make ci`, `make contrat-kongruenz` (9), `make depot-kongruenz`, nouveau test `security_la_source_ne_suit_jamais_dev…` qui rougit sur l'ancien geste | — | ADR-014, ADR-019, Sluis ADR-047 § 4, ADR-048 | 1 | — | — |
| L.5 Sluis Lite : bout en bout sur poste-k3d | **faite et fusionnée le 2026-12-16** sur `main` de Kongruenz (`c5e99f0`, CI complète verte) ; correctif Sluis du jeton fusionné sur `main` de Sluis (`ddfbb52`) ; rien de poussé : grappe livrée relevée par le chemin de 4.6 (preuve, destruction, reconstruction en génération 2, 38 entrées relues), applications relivrées ; Carnet déployée après un consentement nommé (demande `7c73c4ec-def8-4938-8d2b-b3d5772908ce`, commit `cc6adf1`, empreinte `sha256:c9ab2d8e7d0805588c45c450fb21831669ab6b383d0eb50bf19d367237cb034c`, `appliquee`), chaîne vérifiée par rejeu (vue et vérification, 3 entrées, intacte) ; chemin rouge réel (demande `144563d8-…`, `revision_introuvable`) ; `--publier` (sans `dev`), une pile Helm par commit (E-12), exemple de contrat n° 26 ; hypothèses L4b-13 toutes confirmées en grappe ; défaut trouvé dans Sluis (jeton échu après 300 s, L5-6) corrigé sur `story/L5-jeton-renouvele` (`a353c4f`), non fusionné ; arrêts L5-1 à L5-6 (`docs/pilotage/attente-l5.md`) | l5, contrat, harnais (autotest-l5, autotest-etiquette), mutants M-R-L5-1-1, M-R-L5-1-2, M-R-L5-2-1, a-confirmer ; Sluis : `make ci` (678 tests, gitleaks), `make contrat-kongruenz` (9), `make depot-kongruenz` | — | ADR-019, Sluis ADR-047, ADR-048 | 1 | — | — |
| L5-5 Garde de l'amorce sur une source épinglée | faite et fusionnée le 2026-12-17 (CI complète verte) : `livrer-applications.sh` refuse une source `applications` épinglée par une demande consentie et renvoie vers `--publier` puis une demande ; prouvé sur la grappe livrée (sortie 1, épinglage inchangé) | verify, autotest-etiquette, mutants M-R-L5-5-1 et 2 | — | ADR-019, ADR-048 | 1 | — | — |
| M.2 Marche 2 : k3d sur un VPS OVH, répétition en données fictives | ouverte à la clôture de 4.6 (décision du PO) | — | — | `docs/pilotage/feuille-de-route.md` | — | — | — |
| M.3 Marche 3 : K3s natif, un nœud | ouverte au premier revenu ou aux premiers comptes réels | — | — | idem | — | — | — |
| M.4 Marches 4 et 5 : grappe K3s | ouverte à la croissance | — | — | idem | — | — | — |
| S.3 Journaux hors de portée, ancre externe de la chaîne d'audit (#15) | ouverte le 2026-12-16 par l'audit journaux et sauvegardes ; avec M.2 (deuxième machine) ; priorité 2 au planning 2027 | — | — | feuille de route S.3, ADR-020 | — | — | — |
| D12 Sauvegardes verrouillées et restauration probante (#16) | ouverte le 2026-12-16 par le même audit ; verrou objet sur la cible de sauvegarde, test de restauration qui prouve un contenu et pas seulement un code de sortie ; priorité 2, après le palier 1 ; la modalité du verrou (Compliance ou Governance) et la rétention attendent l'arbitrage du PO (A11 du planning) | — | — | ADR-020, feuille de route S.8 | — | — | — |
| E0.1 OS d'entité : squelette du module d'entité lié au binaire, règle V5 élargie (estimé M, 3 cycles) | Agent IA Ready, planifiée en V0, tours 1–3 (`docs/pilotage/plan-os-entite.md`), attend la signature du Gantt | — | — | `docs/conception/os-entite/04-epics-stories.md`, ADR-022 | — | — | — |
| E0.2 OS d'entité : contrat 0.5.0 en ajout seul, noms figés (A-2), test de non-rupture contre 0.4.0 (estimé L, 6 cycles) | Agent IA Ready, planifiée en V0, tours 4–9 (`docs/pilotage/plan-os-entite.md`), attend la signature du Gantt | — | — | `docs/conception/os-entite/04-epics-stories.md`, ADR-022 | — | — | — |
| E1.1 OS d'entité : constituer une entité fictive « Belgique / ASBL », ses deux organes et l'organe désigné (estimé L, 5 cycles) | Agent IA Ready, planifiée en V1, tours 10–14 (`docs/pilotage/plan-os-entite.md`), attend la signature du Gantt | — | — | `docs/conception/os-entite/04-epics-stories.md`, ADR-022 | — | — | — |
| E3.1 OS d'entité : proposer une décision et voter sous son titre (estimé L, 6 cycles) | Agent IA Ready, planifiée en V1, tours 15–20 (`docs/pilotage/plan-os-entite.md`), attend la signature du Gantt | — | — | `docs/conception/os-entite/04-epics-stories.md`, ADR-022 | — | — | — |
| E3.2 OS d'entité : constater le résultat et clore, sans calcul ; le silence ne tranche rien (estimé M, 4 cycles) | Agent IA Ready, planifiée en V1, tours 21–24 (`docs/pilotage/plan-os-entite.md`), attend la signature du Gantt | — | — | `docs/conception/os-entite/04-epics-stories.md`, ADR-022 | — | — | — |
| E2.1 OS d'entité : enregistrer une décision adoptée : admettre, retirer, ouvrir et clore un mandat (estimé L, 6 cycles) | Agent IA Ready, planifiée en V2, tours 25–30 (`docs/pilotage/plan-os-entite.md`), attend la signature du Gantt | — | — | `docs/conception/os-entite/04-epics-stories.md`, ADR-022 | — | — | — |
| E1.2 OS d'entité : réécrire la forme par décision adoptée, identité stable (estimé S, 2 cycles) | Agent IA Ready, planifiée en V2, tours 31–32 (`docs/pilotage/plan-os-entite.md`), attend la signature du Gantt | — | — | `docs/conception/os-entite/04-epics-stories.md`, ADR-022 | — | — | — |
| E4.1 OS d'entité : plafond de la chaîne, durcir le plafond d'un organe, jamais l'affaiblir (estimé M, 3 cycles) | Agent IA Ready, planifiée en V2, tours 31–33 (`docs/pilotage/plan-os-entite.md`), attend la signature du Gantt | — | — | `docs/conception/os-entite/04-epics-stories.md`, ADR-022 | — | — | — |
| E5.1 OS d'entité : vue de l'entité reconstruite au redémarrage, vérification de sa chaîne (estimé L, 5 cycles) | Agent IA Ready, planifiée en V3, tours 34–38 (`docs/pilotage/plan-os-entite.md`), attend la signature du Gantt | — | — | `docs/conception/os-entite/04-epics-stories.md`, ADR-022 | — | — | — |
| E6.1 OS d'entité : liste versionnée des règles nommées, sans effet sur le code (estimé M, 3 cycles) | Agent IA Ready, planifiée en V3, tours 34–36 (`docs/pilotage/plan-os-entite.md`), attend la signature du Gantt | — | — | `docs/conception/os-entite/04-epics-stories.md`, ADR-022 | — | — | — |
| E5.2 OS d'entité : livraison de l'OS d'entité dans la grappe, flux et journaux propres (estimé L, 5 cycles) | Agent IA Ready, planifiée en V4, tours 39–43 (`docs/pilotage/plan-os-entite.md`), attend la signature du Gantt | — | — | `docs/conception/os-entite/04-epics-stories.md`, ADR-022 | — | — | — |

<!-- Télémétrie : relevée à la clôture de chaque story. Sans elle, le CSI n'a rien à recaler et les
     priors [caler] de l'abaque ne se resserrent jamais (gilmry/foyer#10). -->

## Cible de déploiement

<!-- Où livrer quand les gates sont verts (phase L des parcours, rôle pilote/roles/deployeur-heberge.md).
     Le pilote demande la cible UNE fois, l'inscrit ici, et ne redemande plus (pilote/parcours.md).
     SÉCURITÉ : ce registre est commité. Ni jeton, ni mot de passe, ni nom de compte ici, pas même
     dans un chemin (/home/<compte>/…) ou dans une adresse qui le contient. Ce qui identifie le
     compte vit dans `.foyer/cible.env`, fichier local IGNORÉ par git (`git check-ignore` le prouve
     avant qu'on y écrive) ; le jeton d'API reste dans le `.env` du projet, ignoré lui aussi. -->

- **Cible** : poste-k3d (tranche) ; puis, selon `docs/pilotage/feuille-de-route.md`, un VPS OVH en k3d (répétition, données fictives, après 4.6), K3s natif, grappe K3s. Compte, région et adresse : `.foyer/cible.env` (local, ignoré), à remplir par le PO
- **Hébergeur** : <nom de l'hébergeur et de l'offre>
- **Alias SSH** : `<alias>`  <!-- un alias du ~/.ssh/config du poste, qui ne reprend pas le nom du compte -->
- **Référence du site** : <identifiant du site chez l'hébergeur> | créé par le script
- **Adresse publique** : `https://<adresse>` | voir `.foyer/cible.env` si elle contient le nom du compte
- **Dossier d'instance** : `<instance>`  <!-- le nom seul, sans le chemin du compte -->
- **Compte** : voir `.foyer/cible.env` (local, ignoré par git)  <!-- jamais écrit ici -->
- **Version en service** : <version ou tag> · commit `<sha>` · depuis le AAAA-MM-JJ  <!-- vide tant que rien n'est livré : c'est ce qui aiguille le rôle entre premier déploiement et redéploiement -->
- **Version précédente** : <version ou tag> · commit `<sha>`  <!-- celle que le retour arrière remet -->

**Livraison locale** (2026-12-12, story 4.5 ; poste du PO, pas la cible ci-dessus : « Version en
service » reste vide) : grappe k3d `kongruenz-livre` (poste-k3d × dev, levée par Flux depuis Git par
le chemin du gate `terrain`), **laissée levée**. OS d'associé : `http://127.0.0.1:31081` (`/sante`,
`/pret`, `POST /v1/commandes`) ; Keycloak de test : `http://127.0.0.1:31080/realms/kongruenz-tranche`.
Rejouer (idempotent) : `bash harness/livrer-local.sh` ; état : `--etat` ; arrêter en gardant les
données : `bash harness/livrer-local.sh --arreter` ; détruire : `--detruire`. Clés age de test et
parts d'OpenBao chiffrées dans `deploiement/poste-k3d/local/livre/` (ignoré par git). Depuis 4.5b
(2026-12-13), l'OS y est prêt (`/pret` 200) et les flux critiques y sont rejoués par la livraison.

### Livraisons

| Le | Version · commit | Migration de schéma ? | Smoke public (un passage) | Issue | Si échec : sa sortie (étape, code de sortie, ligne d'échec) |
|---|---|---|---|---|---|
| AAAA-MM-JJ | <version> · `<sha>` | non / oui (arbitrage ✅ ADR <n>) | 🟢/🔴 | en service / retour arrière vers <version> | |
| 2026-12-12 | livraison **locale** (`kongruenz-livre`) · `story/4.5-os-grappe` | non | 🟢 smoke local : `/sante` 200, commande sans jeton 401 | levée sur le poste | |
| 2026-12-13 | livraison **locale** (`kongruenz-livre`) · `story/4.5b-flux-grappe` `91f4a4f` | oui, base de dev (0001, 0002, données fictives ; E-7) | 🟢 smoke local, `/pret` 200, flux 1 à 5, révocation, A-9 | levée sur le poste | |
| 2026-12-14 | livraison **locale** (`kongruenz-livre`) · `main` `2472b43` (story 4.6) | non | 🟢 smoke local, `/pret` 200, flux 1 à 5, révocation, A-9, journaux propres ; archive et sauvegardes au Garage de sauvegarde (génération 1) | levée sur le poste | |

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
| 2026-12-16 | avis de sécurité | base Trivy via gate plancher | CVE-2026-97044, 97047, 97048, 97049, 97053, 150246, 119586, 137717 (hautes) | exploitation · E1bis | mainteneur sécurité · correctif-securite | traité sur `correctif/images-2026-12-16` (non fusionné) ; arrêts C-6a à C-6c |
| 2026-12-20 | avis de sécurité | base Trivy via gate plancher | CVE-2026-124747, 38754 (BusyBox), 113351, 115506, 117610, 118370, 137992 (libexpat1), 97050 (Go stdlib) (hautes) ; échéance de CVE-2025-68121 (gosu, critique) le 2026-12-26 | exploitation · E1bis | mainteneur sécurité · correctif-securite | traité sur `correctif/images-2026-12-20` (non fusionné) ; arrêts C-7a à C-7c |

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

| Point | Décision (modalité) | Par | Le | ADR |
|---|---|---|---|---|
| **Choix du barreau et validation du Gantt (release OS d'entité)** | Plan `docs/pilotage/plan-os-entite.md` (48 tours, 43 d'horloge, 58 avec la réserve ; brief : 25 à 45 cycles). Palier : **B, recommandée** : palier 1 = E0.1 à E5.1 et E6.1 sans grappe (43 tours, fermé par `services`), palier 2 = E5.2 en grappe (5 tours) ; A : palier 1 = E0 à E3 et E1.2 (32 tours, routes `GET` de 0.5.0 non servies), palier 2 = E4.1, E6.1, E5.1, E5.2 ; C : un seul palier (48 tours). Avec : Gantt en cinq vagues (E6.1 en V3), une seule place du verrou commun pour la release ; F-9 : ne pas scinder E2.1 d'avance, scinder au déclencheur (fin du rouge non atteinte au tour 3 ou second renvoi au rouge), alternative scinder maintenant ; F-10 : ne pas scinder E0.2, 2 tours de réserve fléchés, alternative E0.2a/E0.2b ; cible de challenge proposée 48 tours ; Scrum maintenu | — | — | ADR-017 (cadre) |
| **Acceptation de la tranche** | Les 16 stories en attente (0.1, 0.1b, 0.2, 0.3, 4.1, 4.2, 4.3, 4.4, 4.5, 4.5b, 4.6, 4.7, L.2, L.3, L.3b, L.4) acceptées, avec leurs réserves écrites au backlog ; « clos la tranche » : phase D ouverte, tag de clôture sur CI verte | PO | 2026-12-20 | — |
| **Structure juridique de départ** (note `docs/domaine/cadrage-structure-juridique.md`, 2026-12-20) | **ASBL de droit belge** (publication au Moniteur 177,27 € TVAC), retenue par le PO parmi quatre options (SAS France puis SCOP recommandée, SCOP d'emblée, SRL belge). Rouvre la décision du 2026-12-12 « établissement en France ». Conséquences connues : aucun avantage patrimonial aux membres ; un SaaS vendu comme activité principale relève de l'impôt des sociétés ; pivot possible seulement vers une société coopérative agréée entreprise sociale, actif net en réserve indisponible. **À valider par un juriste** (résidence des associés et siège de direction effective : non recherchés) ; rien de juridique n'est codé avant | PO | 2026-12-20 | — |
| **OS d'entité (coopérative, conseil) : demandé par le PO le 2026-12-20** | **Tranché le 2026-12-20** : tranche close puis porte `release` ; structure seule, règles de droit nommées et non codées ; un seul OS (le conseil = organe d'administration) ; « associé » gardé ; options recommandées de Q4 à Q10 du brief (`docs/conception/os-entite/01-product-brief.md`, § Décisions du PO). Contexte d'origine : Contradictions relevées : (1) RFC exosquelette, « Ordre de construction », point 6 : les OS d'entité viennent « après le cadrage réglementaire », non fait (A12 : glossaire partiel, aucune règle de droit français, Légifrance refusé à l'agent ; « Glossaire du domaine (SARL, régime SCOP, CAE) » encore à confirmer) ; (2) RFC, « Règle de décision » : « Rien n'est adopté tant que les points à valider avec un juriste n'ont pas reçu de réponse » ; (3) lettre de mission et PRD : OS d'entité hors périmètre ; (4) une seule porte de construction à la fois (Foyer `pilote/signaux.md`) : `nouveau` est encore en phase C, sans clôture ni tag. Options posées au PO : structure seule, règles de droit marquées à confirmer et non codées (recommandée), ou juriste d'abord ; clore la tranche puis ouvrir `release` (recommandée), ou nouvelle épopée dans la porte `nouveau` | PO | — | — |
| Dérogation contrat en conception (C-2) | E0.2 tient lieu de contrat de conception (élément 0 de `skills/contrat-api.md`) : en premier, avant tout code du domaine, aucune maquette n'en dépend (option recommandée du Validateur, `docs/conception/os-entite/05-validation.md`) | PO | 2026-12-20 | — |
| Motif des identifiants protégés (C-1 du Validateur) | La story E0.1 élargit le motif `PROTEGE` de `harness/mutants.py` aux identifiants `FR-E<nn>` et `NFR-E<nn>` du PRD, avec l'autotest qui prouve qu'un identifiant faux rougit toujours ; les identifiants du PRD restent tels quels | PO | 2026-12-20 | — |
| Gardes d'état (QS-2) | Jugées à la proposition et à l'enregistrement ; une décision adoptée devenue inexécutable reste adoptée et non exécutée | PO | 2026-12-20 | — |
| Bornes de taille (QS-1) | 16 fondateurs, 0 à 16 administrateurs initiaux, 200 éléments par liste de la vue, 200 versions de forme ; figées au contrat 0.5.0 (E0.2) | PO | 2026-12-20 | — |
| A5 · sens d'ADCON et d'OPCON | ADCON = *administrative control* (contrôle administratif), OPCON = *operative control* (contrôle opératif) ; les rattachements par type du PRD en découlent et restent relus par le PO à la story 2.2 | PO | 2026-12-12 | — |
| A6 · DoD 7 et mémoire | « débrouille-toi avec les 7 Go, on ne fera pas de test de montée en charge » : la reconstruction depuis Git et la restauration se prouvent sur le poste de 7 Go ; pas de test de charge | PO | 2026-12-12 | — |
| R1 · proposition côté cockpit (story 3.2) | « proposition acceptée » : la colonne « Chaîne » du portefeuille, en lecture seule, est retenue ; son application dans Foyer reste un geste humain (les agents n'écrivent pas dans Foyer) | PO | 2026-12-12 | — |
| A8 · espaces de noms | familles (confiance, donnees, os, applicatifs) en espaces de noms, chacune étiquetée de sa zone Sluis ; la zone est l'unité d'éclatement | PO | 2026-12-12 | ADR-018 |
| ADR-018 · terrain fractal | signé tel qu'amendé le 2026-12-12 (motif de la RFC, sept étapes, familles par zone) | PO | 2026-12-12 | ADR-018 |
| A10 · branche dev | « Branche `dev` avec règles assouplies (liste courte, écrite, bloquante à la promotion) et branche `staging` identique à la production » ; le socle ne s'assouplit jamais (lettre) | PO (synthèse du 2026-12-12, `docs/sources/`) | 2026-12-12 | ADR-015 à amender |
| A9 · lecture du cockpit | registre de faits en fichier : `registre-faits.json` = un `PageFaits` du contrat, écrit côté Kongruenz (`harness/registre-faits.sh`, story 3.1), lu par le cockpit en lecture seule ; la preuve « le cockpit l'affiche » attend l'application côté Foyer par l'humain | PO | 2026-12-12 | proposition 3.2 |
| Arrêts terrain A-1, A-2, A-3, A-4, A-6, A-7 | retenus par défaut (mandat, options recommandées, réversibles) : base Keycloak propre en `confiance` ; flux techniques ajoutés nommément à la matrice § 8 ; flux entre zones éclatées hors tranche ; étiquettes de nœud seules sur poste-k3d ; Keycloak par l'opérateur officiel, mémoire mesurée avant ; exposition au poste contrôlée par les Services. DoD 3 lu littéralement : « entre espaces de noms » | superviseur, par défaut | 2026-12-12 | à relire par le PO |
| A11 · secrets d'amorçage | « installe sops et age » : sops v3.13.3 et age v1.4.0, binaires officiels, empreintes vérifiées, épinglés dans `deploiement/versions.env` | PO | 2026-12-12 | ADR-016 (outil, pas crate) |
| A12 · sources de droit | « glossaire partiel pour la tranche » : domaine minimal, aucune règle de droit français ; recherche à reprendre avec un accès officiel | PO | 2026-12-12 | — |
| A4 · chrono | « garde chrono » : alerte « non maintenu » RUSTSEC-2026-0543 gardée ignorée avec raison dans `deny.toml` jusqu'à une alerte de vulnérabilité réelle | PO | 2026-12-12 | ADR-016 |
| A7 · ADR-003 et ADR-008 | « marque ADR-003 et ADR-008 remplacés en partie » : statuts amendés (ADR-011 et inventaire des modules retirés) | PO | 2026-12-12 | ADR-003, ADR-008 |
| A1 · plan et barreau | « plan et barreau signés » : `docs/pilotage/plan.md` signé, ADR-017 (Scrum) accepté ; sa clause de révision (agents en parallèle) est atteinte, réexamen Nexus à proposer | PO | 2026-12-12 | ADR-017 |
| A2 · fusion sur `main` | « fusion en bloc sur CI verte » : les stories closes entrent sur `main` en bloc, chaque bloc après `bash harness/ci.sh` vert ; rien n'est poussé | PO | 2026-12-12 | ADR-015 |
| Type parent | « Types au format `module.agrégat.Nom`, avec version du type et type parent » : chaque type déclare son parent | PO (synthèse) | 2026-12-12 | story 1.2 |
| Feuille de route OVH | « on va faire cette feuille de route là » : tranche, puis Sluis Lite (L.1 à L.5), puis M.2 (VPS OVH k3d, répétition en données fictives, ouverte à la clôture de 4.6), M.3 (K3s natif, premier revenu), M.4 (grappe K3s, croissance) | PO | 2026-12-12 | `docs/pilotage/feuille-de-route.md` |
| Sluis Lite | ADR-019 accepté par le PO le 2026-12-12 (« Signe les 2 ADR, vas-y »), Sluis ADR-047 contresigné le même jour sur sa branche locale ; demande initiale : « tu crées dans le dépôt Kongruenz un ADR et dans le dépôt Sluis un ADR pour Sluis Lite et on fait converger les deux projets » : ADR-019 (Kongruenz) et Sluis ADR-047 proposés, non signés ; dérogation du PO à la règle « les agents n'écrivent pas dans Sluis », limitée à cet ADR, sur branche locale non poussée ; travail hors tranche, après 4.5 | PO | 2026-12-12 | ADR-019, Sluis ADR-047 |
| 4.6 · ce qui survit hors du poste | « Garage de sauvegarde à part » (option 2) : les sauvegardes vivent dans un Garage hors de la grappe (conteneur sur le poste, puis une autre machine), où CNPG archive directement et que la reconstruction relit ; la story 4.4 est rouverte, un flux sortant est déclaré. La conception détaillée est ADR-020, signé tel quel par le PO le 2026-12-14 (« Signe l'ADR-020 tel quel, vas-y ») ; option écartée : copie chiffrée hors de la grappe par un client S3 en conteneur | PO | 2026-12-14 | ADR-020 |
| B-1 · version de Rust | « amende ADR-002, passe à Rust 1.89 » : MSRV 1.89, `rust-toolchain.toml` et `rust-version` suivent ; CI complète verte sous 1.89 ; la 2.3 reprend ; option écartée : ignorer les 8 alertes | PO | 2026-12-12 | ADR-002 amendé |
| Étiquette OCI par commit (écart à Sluis ADR-047 § 4, L4b-5) | « étiquette par commit » (option recommandée) : une révision propre est poussée sous l'étiquette de son commit, puis étiquetée `dev` ; l'exécutant épingle `spec.ref.tag: <commit>` ; options écartées : accepter l'écart, lire le manifeste au registre | PO | 2026-12-15 | ADR-014, Sluis ADR-048 |
| Fiche unique des arrêts (41 points), arrêts L5-1 à L5-6 et amendements d'ADR-014 et d'ADR-018 § 0 | « tout validé » : les options recommandées de la fiche sont retenues (les deux « changer », n° 2 et n° 26, faits en L.5) ; amendements signés ; L5-5 : l'amorce refuse une source épinglée ; poussée des `main` de Kongruenz et de Sluis | PO | 2026-12-16 | ADR-014, ADR-018, `docs/pilotage/fiche-arrets-2026-12-15.md` |
| Gosu (échéance du 2026-12-26, sans prolongation possible) | « Retirer gosu » (option recommandée) : le harnais construit une image dérivée de l'empreinte postgres épinglée, sans `/usr/local/bin/gosu` (le gate migrations tourne déjà en `--user postgres`), analysée par le plancher comme l'image de l'OS ; paquets Alpine mis à niveau ; constats gosu retirés. Vérifié le 2026-12-20 : `postgres:18.7-alpine` pointe `sha256:8b91ad9f…` (construite le 2026-12-16), gosu 1.20 sur Go stdlib v1.24.6, comme la variante Debian. Options écartées : recompiler gosu (dépendance golang nouvelle), laisser rougir | PO | 2026-12-20 | 03b § 4 ; `attente-plancher.md` C-7 |
| k3s préversion et gosu (échéances du 2026-12-19) | « applique la préversion, prolonge l'exception » : k3s v1.37.4+k3s1 (`prerelease: true`, publiée le 2026-12-16) épinglée par empreinte, ce qui lève pour elle la règle « publication stable seulement » de l'arbitrage du 2026-12-13 (Trivy du 2026-12-17 : aucune critique, 4 hautes déjà datées, contre 26) ; exception gosu CVE-2025-68121 (critique, gate migrations) prolongée au 2026-12-26, inscrite dans l'exception (`arbitrage`), que le juge borne à une seule prolongation d'un délai du plan | PO | 2026-12-17 | 03b § 4 |
| k3s · pion/dtls (échéance des exceptions critiques : 2026-12-19) | « attendre la stable » (option 2) : `K3S_IMAGE` inchangé, aucune préversion épinglée ; la story est rejouée dès la sortie de k3s v1.37.4 stable (empreinte, Trivy, gate terrain, relivraison locale) ; si elle n'est pas sortie le 2026-12-19, les deux exceptions critiques (CVE-2026-135388, 135389) sont prolongées jusqu'au 2026-12-26 (7 jours, plan 03b § 4), pas au-delà sans nouvel arbitrage ; option écartée : la préversion v1.37.4-rc3 (règle « publication stable seulement ») | PO | 2026-12-13 | — |

## Journal (chronologie courte)

- 2026-12-16 — Audit journaux et sauvegardes (référentiel CyFun 2025 IMPORTANT, clauses de l'assureur) : #15 (S.3) et #16 (D12) ouvertes, priorité 2 au planning 2027 ; référentiels du dossier S.9 tranchés par le PO. Retour d'expérience pour S.4 et S.11 : Falco (observation) et Tetragon (audit, action `Post` seulement) tournent depuis ce jour sur l'hôte Compose de l'écosystème ; pics de démarrage mesurés 592 Mo (Falco) et 273 Mo (Tetragon), 75 à 130 Mo au repos, à prévoir dans le dimensionnement des nœuds de M.2. Restent au PO : verrou Compliance, second fournisseur de sauvegarde, rétention de 12 mois.
- 2026-12-12 — Story 4.5 (`story/4.5-os-grappe`) : image de l'OS (Containerfile multi-étapes, distroless « static », utilisateur 10001, sans shell, 9,7 Mo) construite depuis les fichiers suivis, analysée par le plancher (Trivy, aucune faille, nomenclature CycloneDX) ; déployée par Flux (`os-zone-1`) à son empreinte, vérifiée sur le pod ; santé et refus de jetons (flux 4 en partie) prouvés dans la grappe ; latence p95 1,4 à 1,8 ms, OS 1 Mio. Flux 1, 2, 3, 5 et A-9 non prouvés : le binaire de `main` branche des ports absents. Arrêts E-1 à E-6 dans `docs/pilotage/attente-4.5.md` (E-3 : 172.28.0.0/16 pris sur le poste par un autre projet, sous-réseau devenu paramètre d'instance).

- 2026-12-10 — Pilote lancé depuis la lettre de mission (Foyer `d62fccd` sur main) ; Q0 = nouveau ; registre créé.
- 2026-12-10 — Analyste : product-brief v0.1 depuis la lettre et les deux RFC (révision 9) ; R1 ouvert (le cockpit ne lit pas de fait d'audit).
- 2026-12-10 — PO : brief validé ; R1 « cockpit est un produit foyer » → contrat de vue côté Kongruenz, proposition à l'humain côté cockpit (lecture à confirmer). PM : PRD v0.1.
- 2026-12-10 — PO : PRD validé. Architecte : architecture v0.1, `docs/contrat/openapi.yaml`, ADR-011 à 016 proposés, plan de vulnérabilités.
- 2026-12-11 — PO : ADR-011 event sourcing, ADR-014 OCI local, ADR-015 main + stories, ADR-016 accepté avec actix-web au lieu d'axum.
- 2026-12-11 — PO : architecture et plan de vulnérabilités signés, ADR-012 et 013 acceptés. Scrum Master : 27 stories, ≈ 26 j, ≈ 115 cycles.
- 2026-12-11 — PO : stories signées. Validateur : CONCERNS, 97/100 ; I-1 bloquante (DoD 2, refus d'un événement non signé à la réception).
- 2026-12-11 — PO : port de révocation (I-2), rebouclage autorisé. PRD, architecture, contrat, stories en v0.2 (story 1.10, 28 stories, ≈ 27 j). Validateur : PASS 100/100.
- 2026-12-11 — PO : v0.2 signées, sortie de BMAD. Pilotage : plan en 7 vagues, 28 passes, barreau Scrum proposé (ADR-017).
- 2026-12-11 — PO : `/goal` « terminer le projet, options par défaut les plus proches de la vision ». Plan et barreau retenus par défaut, non signés (A1).
- 2026-12-12 — B0 : aucun kit copié, harnais taillé sur kit-actix @ `2644700`. Story 0.1 : référence trouvée rouge (uuid exige rustc 1.89 sous le résolveur 2 ; `deny.toml` illisible ; `uuid` manquant au bus ; clippy ; test banko-compliance) ; réparée sauf banko-compliance (A3). Six gates verts, ci-complet vert. PO : ménage disque WSL (`/` 145 → 106 Go).
- 2026-12-12 — PO : retirer les modules d'exemple, garder les OS et les bus (Graça). Cinq modules retirés, idées utiles inventoriées (`docs/conception/inventaire-modules-retires.md`) ; A3 levé, A4 réduit à chrono, A7 ouvert. CI verte sur tout le workspace, sans exclusion.
- 2026-12-12 — PO : ADCON = contrôle administratif, OPCON = contrôle opératif (A5) ; preuve sur 7 Go, pas de test de charge (A6).
- 2026-12-12 — PO : applicatif en hiérarchie Helm, plomberie K3s en Kustomize, dev → staging → production sur poste/VPS k3d, VPS K3s, grappe autogérée, fédération, « reprendre le motif fractal » et Sluis → ADR-018 proposé ; seule `poste-k3d × dev` est levée dans la tranche, le reste est rendu. Pilotage : 1 superviseur + 2 sous-agents.
- 2026-12-12 — Story 0.2 close : gate `contrat` vert (schémas sans dérive, schéma et serde d'accord sur 56 exemples, aucun texte libre), mutants 4/4 tués, ci-complet 7/7. Divergence connue non testée : un entier `1.0` accepté par le schéma, refusé par serde.
- 2026-12-12 — Story 0.3 close : `associe-domain` et `associe-application` (squelettes purs), binaire de tranche qui annonce noyau, bus, associe ; règle V5 du gate verify (le binaire ne lie que noyau, bus, contrat, associe-*), prouvée rouge par le harnais ; mutant M-ADR-003-1 tué. L'hypothèse « fonctionnalité Cargo `tranche` ou binaire dédié » (architecture § 4) est sans objet depuis 0.1b : ni l'un ni l'autre, la borne est V5.
- 2026-12-12 — Story 3.2 : `docs/propositions/cockpit-lecture-faits.md` (colonne « Chaîne » au portefeuille, lecture seule, valeurs de forme fermée, aucun droit d'écriture) adressée au PO, rien écrit dans Foyer ; règle V6 du gate verify (aucun lien versionné ne sort du dépôt), prouvée rouge par le harnais. Limite : un agent qui écrirait directement dans un dépôt voisin n'est pas vu par un gate de Kongruenz ; il est tenu par les consignes des sous-agents.
- 2026-12-12 — T.1 ouverte : `docs/vivante/flux-critiques.feature` (les cinq flux du PRD § 9) et gate `doc-vivante` (lien, cible, secret), ses quatre classes prouvées par le harnais ; il reste hors `ci.sh` jusqu'à ce que les tests des épopées 1 et 2 soient liés.
- 2026-12-12 — PO : proposition cockpit acceptée (R1). Rien n'est écrit dans Foyer par un agent.
- 2026-12-12 — Revue de conformité lettre et RFC contre le backlog : A8 (familles/zones), A9 (cockpit), A10 (branche dev) mis en attente ; écarts sans arbitrage consignés pour correction (motif fractal défini par la RFC, sept étapes d'échelle, dernier hachage hors zones 1 et 2, analyse des images et migrations réversibles au plancher).
- 2026-12-12 — PO : A8 validé (familles étiquetées par zone), ADR-018 signé.
- 2026-12-12 — Synthèse de la conversation du PO reçue (`docs/sources/2026-12-12-synthese-conversation.md`, avec la RFC de l'exosquelette) : elle tranche A10 et rend le type parent obligatoire (écart du contrat et de la story 1.2, transmis au noyau). Reste ouvert A9 (forme de la lecture du cockpit). Accès à la recherche web annoncé : il débloque T.3.
- 2026-12-12 — PO : A9 tranché, cockpit par registre de faits en fichier ; proposition 3.2 mise à jour (le cockpit n'a plus ni jeton ni accès réseau à Kongruenz).
- 2026-12-12 — Terrain (sous-agent) : 4.1 et 4.2 vertes sur `story/4-terrain` (fef3d8b, 33b4b4c) ; k3d levé puis détruit, ~1,9 Go utilisés pendant le test ; 4.3 et 4.4 bloquées par A11 ; arrêts A-1 à A-7 consignés, retenus par défaut sauf A-5 (A11).
- 2026-12-12 — T.3 : agent lecteur (lecture web seule, aucun droit d'écriture ni d'action) ; Légifrance 403, les-scop.coop anti-robot ; glossaire proposé partiel ; A12 en attente.
- 2026-12-12 — PO : A11 (sops et age installés, épinglés) et A12 (glossaire partiel) tranchés ; 4.3 et 4.4 débloquées.
- 2026-12-12 — PO : A4 (chrono gardé) et A7 (ADR-003 et ADR-008 remplacés en partie) tranchés ; statuts des deux ADR amendés.
- 2026-12-12 — PO : A1 (plan et barreau signés) et A2 (fusion en bloc sur CI verte) tranchés ; plus aucun arbitrage en attente.
- 2026-12-12 — Bloc 1 fusionné sur `main` (local, rien de poussé) : 0.1 à 0.3, 1.1 à 1.4, 1.6 et type parent, 3.2, T.1, T.3, 4.1, 4.2 ; CI complète verte (26 mutants tués, rendu 155 vérifications), ci-complet 9/9. Suite : stories en cours sur `story/1-noyau`, `story/4-terrain`, `story/2-associe`.
- 2026-12-12 — Associé (`story/2-associe`) : 2.1, 2.2, 3.1 et T.1 (cinq flux liés, doc-vivante dans ci.sh) faits, CI verte, 39/39 mutants tués ; 2.3 arrêtée par B-1 ; B-2 à B-8 consignés dans `docs/pilotage/attente-associe.md`, dont B-8 (ordre de publication aux abonnés, risque réel) confié au noyau.
- 2026-12-12 — PO : B-1 tranché, ADR-002 amendé (MSRV 1.89) ; CI complète verte sous 1.89 sur `main` (26 mutants tués), après une correction de doc exigée par clippy 1.89.
- 2026-12-12 — Plancher complet (lettre, point 5) et inventaire T.2 fusionnés sur `main` : Trivy v0.77.0 (images), migrations réversibles, 103 marquages inventoriés (gate `a-confirmer`) ; CI complète verte, 30 mutants tués. Arrêts C-1 (image du binaire à la 4.5), C-2 (rôle `kongruenz_app` à créer avant les migrations, à régler à la fusion de 1.7), C-4 (82 constats datés, premier échu le 2026-12-19 ; k3s v1.35.11 côté terrain) dans `docs/pilotage/attente-plancher.md`.
- 2026-12-12 — Associé fusionné sur `main` : 2.1, 2.2, 2.3 (adaptateur HTTP actix-web, 16 codes de refus), 3.1, T.1 (doc-vivante dans ci.sh) ; CI complète verte avant la fusion (48 mutants tués). Restent B-9 (`POST /v1/revocations`, `GET /v1/schemas/…` non servis) et B-6/B-7 appliqués par défaut. Fusion du terrain retirée de `main` (images rouges au scan) et renvoyée au terrain.
- 2026-12-12 — PO : feuille de route OVH retenue (`docs/pilotage/feuille-de-route.md`) ; M.2 ouverte en répétition à la clôture de 4.6.
- 2026-12-12 — PO : Sluis Lite (MCP local en stdio qui demande, Kongruenz qui consent, Flux qui applique). ADR-019 proposé sur `adr/019-sluis-lite` ; Sluis ADR-047 proposé sur la branche locale `adr/047-sluis-lite` de Sluis (`61f6c1f`), non poussé. Proposition de reprise des briques par Sluis : `docs/propositions/sluis-depuis-terrain.md`.
- 2026-12-12 — PO : amendement 1 de l'ADR-019 accepté (urgence « bris de glace » : 30 min renouvelables, un humain nommé, l'exécutant agit, jamais l'agent) ; story L.6 au backlog.
- 2026-12-12 — 4.5 et D.1 fusionnées sur `main` (CI complète verte, services compris, 84 mutants tués) ; livraison locale levée : OS 31081, Keycloak 31080, Taginy 31090, Carnet 31091, cockpit 3100.
- 2026-12-12 — PO : A-14 option A (l'associé vérifie par `relire_et_verifier_revocations`, l'ancienne vérification retirée) ; registres de Taginy et Carnet : je corrige le seul bloc « En-tête machine », branche locale, sans pousser ; k3s : monter vers une version corrigée (pion/dtls) ; sondes du cockpit : pas avant M.2.
- 2026-12-12 — k3s et pion/dtls (sous-agent, `story/k3s-correctif`) : **aucune publication stable ne corrige**. Docker Hub (`rancher/k3s`) et GitHub (`k3s-io/k3s`, publications) au 2026-12-12 : après v1.37.3, v1.36.7 et v1.35.11 (2026-12-02), seules des préversions (v1.37.4-rc1 à rc3, v1.36.8-rc1 à rc3, v1.35.12-rc1 à rc3, `prerelease: true`). Trivy 0.77.0, commande du plancher (`--list-all-pkgs` en plus) : v1.37.3, v1.36.7 et v1.35.11 embarquent `github.com/pion/dtls/v3` v3.1.4 dans `bin/k3s` (CVE-2026-135388 et 135389 critiques, 135390 et 135392 hautes) ; v1.37.4-rc3-k3s1 (`sha256:3ec97b902f344febff65a1376de17bc2d4839324e5fd9521ab566883d598d2fb`, 2026-12-11) embarque v3.1.16 et n'en porte plus aucune ; critiques ou hautes corrigeables 9 → 4 (CVE-2026-95839 containerd aussi levée ; restent CVE-2026-78661 x/net et CVE-2026-56854 x/crypto). `K3S_IMAGE` et les échéances des exceptions inchangés ; arbitrage « k3s · pion/dtls » ouvert. Gate terrain non rejoué : rien de déployé ne change.
- 2026-12-13 — 4.5b (`story/4.5b-flux-grappe`, suite de 4.5 : 4.6 est la reconstruction) : A-14 option A appliquée ; binaire branché sur ses adaptateurs réels ; V5 élargie (E-8), royaume `kongruenz-tranche` (E-9), schéma proposé joué sur os-pg de dev (E-7), jeton OpenBao de 768 h (E-10), révocations perdues au redémarrage du pod (E-11).
- 2026-12-13 — 4.5b close : relivraison dans `kongruenz-livre` verte de bout en bout (smoke, `/pret` 200, flux 1 à 5, révocation, A-9) après quatre défauts vus seulement en grappe déjà livrée : jeton OpenBao mal lu, pile repoussée sous la même version gardée par Flux (E-12), CNPG sans CONNECT pour PUBLIC (E-13), domaine de recherche Tailscale muet qui arrête le résolveur musl (E-14). CI complète verte sur le head, gate `terrain` compris.
- 2026-12-13 — PO : k3s, « attendre la stable » ; prolongation des deux exceptions critiques jusqu'au 2026-12-26 si v1.37.4 n'est pas sortie le 2026-12-19.
- 2026-12-13 — 4.5b et la décision k3s fusionnées sur `main` (A2) ; CI complète verte sur `main` à `d1500b1` (`KZ_SERVICES=1 bash harness/ci.sh`, 39 min) ; gate `terrain` vert sur le head de 4.5b ; rien de poussé.
- 2026-12-13 — Story 4.7 (DoD 8) close et fusionnée sur `main` : aucune valeur de Secret, aucun jeton émis, aucune donnée personnelle fictive ni marqueur de charge dans les journaux de tous les pods ni dans les métriques de os-pg, après le parcours complet ; gate `terrain` vert. Ordre du plan (V6) : 4.7 puis 4.6.
- 2026-12-14 — Story 4.6 (DoD 7) : le PO retient un Garage de sauvegarde hors de la grappe et signe ADR-020 tel quel ; la story 4.4 est rouverte (archive et instantané d'OpenBao sortis de la grappe, ses cas rejoués contre le Garage de sauvegarde dans le gate `terrain`, vert) ; gate `reconstruction` vert au premier passage. Amendements d'ADR-014 et d'ADR-018 § 0 proposés, non signés. Feuille de route : axe sécurité S.1 à S.9 (demande du PO).
- 2026-12-14 — Grappe livrée `kongruenz-livre` basculée sans destruction (ADR-020 § 10) : base archivant vers son Garage de sauvegarde `kz-sauvegardes-livre` (génération 1, os-pg redémarrée), sauvegarde de base et instantané d'OpenBao gardés, génération 1 restaurable ; smoke, flux 1 à 5, révocation, A-9 et journaux propres verts ; Taginy et Carnet verts. État local de la livraison désormais dans le dépôt principal (copie de celui de la worktree 4.5b).
- 2026-12-14 — Demande du PO : « changer le readme, expliquer la vision et tout pousser sur le dépôt ». README réécrit (vision, principes, ce qui est prouvé et ses limites, feuille de route) ; prénom du second associé remplacé par son rôle avant publication ; `main` poussé sur `origin` (dépôt public), gitleaks sur les commits poussés : aucune fuite. La règle A2 « rien de poussé » est levée pour `main` par cette demande.
- 2026-12-14 — Décision du PO : « Option 2 et vire le nom de l'associé ». `cargo-audit` gardé, deux avis ignorés avec leur raison (`.cargo/audit.toml` : pilotes SQLite et MySQL de sqlx présents dans Cargo.lock, jamais compilés). Historique de `main` réécrit depuis `43db7e7` pour retirer le prénom du second associé (ADR-019, brief produit), poussé en force ; arbre final identique ; les identifiants de commits cités dans les docs suivent la réécriture.
- 2026-12-14 — Story L.2 (Sluis Lite) fusionnée sur `main` sous A2 et poussée : domaine et cas d'usage du déploiement consenti ; gates légers verts après rebasage sur l'historique réécrit (mutants 98/98 joués avant le rebasage, code inchangé par lui). Arrêts L2-1 à L2-9 à relire par le PO. Prochaine : L.3 (adaptateur et élargissement de la règle V5, décision du PO).
- 2026-12-14 — Décision du PO (« ok », en réponse à la demande d'élargir la règle V5) : le binaire de la tranche peut lier `deploiement-domain`, `deploiement-application` et l'adaptateur du déploiement. Story L.3 ouverte.
- 2026-12-14 — Story L.3 fusionnée sur `main` sous A2 et poussée : déploiement branché au binaire ; tous les gates sans grappe verts (plancher et harnais rejoués par le superviseur). Avant L.4, le PO tranche L3-7 (publication des faits du déploiement : l'option 2 touche le contrat, `Fait.etat` et `Fait.role`).
- 2026-12-14 — Décision du PO (« valide ») : L3-7 option 2, l'exécutant lit la cible autorisée dans le fait signé, exposée par une vue des demandes (contrat 0.4.0) ; L2-5 option 2, codes de refus propres au déploiement dans la même version. Story L.3b ouverte.
- 2026-12-14 — Story L.3b fusionnée sur `main` sous A2 et poussée : contrat 0.4.0 (additif), l'exécutant peut lire la cible autorisée dans le fait signé ; tous les gates sans grappe verts (`services` rejoué par le superviseur sur l'arbre final). Prochaine : L.4, l'exécutant côté Sluis (dépôt Sluis : écriture seulement sur accord du PO).
- 2026-12-14 — Accord du PO (« oui ») pour écrire dans le dépôt Sluis local sur une branche dédiée, sans pousser : story L.4 ouverte.
- 2026-12-14 — Story L.4 faite dans Sluis (branche locale, non poussée) ; `make ci` vert rejoué par le superviseur. L.5 bloquée par deux décisions : contrat v2 du dépôt cible (Sluis ADR-047, précision 5) et genre de source Flux (`OCIRepository` du terrain de Kongruenz). Exemple incohérent du contrat signalé (L4-6 : `Deploiement/valide-autorisee` contre `Verification/valide-deploiement`).
- 2026-12-14 — Décision du PO (« oui, lance L.4 dans Sluis », en réponse aux deux recommandations) : contrat v2 du dépôt cible dans Sluis par un ADR qui amende ADR-034 ; garder l'`OCIRepository` (ADR-014), l'exécutant épingle l'artefact du commit autorisé, la publication reste au harnais. Story L.4b ouverte dans Sluis.
- 2026-12-14 — Le PO arrête le travail (« pour le moment on arrête tout, mets à jour tous les dépôts ») : `main` de Kongruenz poussé ; branches `adr/047-sluis-lite`, `story/L4-executant-sluis-lite` et `story/L4b-contrat-v2-oci` poussées sur Sluis (sans fusion ni PR). Reprise : signature d'ADR-048 et choix de l'étiquette par commit, puis L.5.
- 2026-12-14 — PO (« tout validé ») : paliers de substrat alignés avec Sluis (ADR-049) : poste-k3d, vps-k3d, vps-k3s à la demande, Kubernetes managé zones regroupées, palier RGPD, éclatement des zones, puis Keycloak et OpenBao de plateforme ; ceux de Kongruenz restent des briques de son application. ADR-021 proposé, feuille de route amendée, sur la branche `adr/021-paliers-de-substrat` (PR brouillon), rien de fusionné.
- 2026-12-14 — Le PO accepte tout (« tout est accepté, fais toutes les fusions sur les branches principales ») : Kongruenz ADR-021 et précision d'ADR-018 (PR #1) ; Sluis ADR-048 (contrat v2) et ADR-049 (paliers) ; amendement Kubernetes managé de Foyer (PR #94). Fusions : Sluis `main` reçoit ADR-047, L.4, L.4b et ADR-049 (`762c9cc`, `make ci` vert, cookie, serde_json et url montés pour cinq avis RustSec) ; Foyer `main` reçoit `dev`. Restent hors de ces fusions : Sluis PR #106 (ADR-045) et #115 (plateforme du palier 2), jamais discutées.
- 2026-12-14 — PO (« oui ») : sur `main` de Sluis, image corrigée (libc6 deb12u15, CVE-2026-136270, étage `glibc` du Dockerfile ; images publiées) et PR #106 (ADR-045, proposé) et #115 (plateforme du palier 2) fusionnées (`2d77f91`, CI et image vertes).
- 2026-12-15 — Décision du PO (étiquette par commit, option recommandée, en réponse à l'écart à Sluis ADR-047 § 4 signalé par ADR-048 et L4b-5) : le harnais pousse aussi une étiquette égale au commit, l'exécutant de Sluis l'épinglera ; options écartées : accepter l'écart (fenêtre sur `dev`), lire le manifeste au registre avant tout geste. Story L.4c ouverte et faite côté Kongruenz sur sa branche.
- 2026-12-15 — Accord du PO (« oui ») pour écrire dans Sluis : l'exécutant vise l'étiquette du commit (branche locale `story/L4c-epingler-etiquette-commit`, `7fc7cc1`, `make ci` vert), ADR-048 précisé, L4b-5 tranché. Rien de poussé ni de fusionné.
- 2026-12-15 — PO (« tout est accepté, go ») : L.4c fusionnée sur `main` de Kongruenz et de Sluis après CI complète verte (rien de poussé) ; fiche unique des arrêts à relire versée (`docs/pilotage/fiche-arrets-2026-12-15.md`) ; L.5 ouverte.
- 2026-12-16 — Story L.5 jouée (branche `story/L5-bout-en-bout`, rien de poussé ni fusionné). Grappe livrée relevée (fiche n° 1) : OpenBao trouvé scellé et descellé, `--preuve` (proposition `3fb49c86-…`, 38 entrées), `--detruire`, `--reconstruire` vert (génération 2 depuis la 1, 38 entrées relues), applications relivrées (secrets d'applications de la première livraison, chiffrés vers une clé détruite, mis de côté sans suppression). Premiers faits `deploiement.demande` hors des tests et premiers comptes rendus réels de l'exécutant (données fictives). Premier passage du gate `l5` : chemin vert appliqué, chemin rouge **rouge** (jeton de l'exécutant échu après 900 s d'attente, 401 `jeton_expire`, rien rendu, demande `0030eaae-…` restée `autorisee`) ; correctif dans Sluis (test rouge puis vert, branche locale `story/L5-jeton-renouvele`, `make ci` vert), demande relancée et close (`revision_introuvable`, constat accepté) ; gate `l5` rejoué vert de bout en bout. Grappe livrée finale saine : `/pret` 200, Taginy et Carnet en santé, toutes les Kustomizations prêtes, source des applications épinglée sur `cc6adf1`.
- 2026-12-16 — PO (« oui ») : correctif Sluis du jeton (`story/L5-jeton-renouvele`) fusionné sur `main` de Sluis après `make ci` vert (`ddfbb52`) ; L.5 fusionnée sur `main` de Kongruenz (`c5e99f0`) après CI complète verte, le gate `harnais` rejoué seul après un rouge de charge du poste (PostgreSQL non prêt en 60 s, hors périmètre de L.5). Rien de poussé.
- 2026-12-16 — PO (« tout validé, go ») : fiche des arrêts retenue telle que recommandée, amendements d'ADR-014 et d'ADR-018 § 0 signés ; `main` de Kongruenz réconcilié avec le travail poussé en parallèle (axe S, Dependabot, #15, #16) puis poussé (`8355924`) ; story L5-5 ouverte et faite sur sa branche (garde prouvée en grappe).
- 2026-12-16 — Signal (avis de sécurité, base Trivy via le gate plancher) : huit failles hautes, aucune critique. Mainteneur sécurité, `correctif-securite`, branche `correctif/images-2026-12-16` : PostgreSQL du gate migrations réépinglé (krb5), Taginy API reconstruite au même commit (shadow) ; 26 constats datés au 2027-01-15 (Flux, opérateur CNPG, OpenBao : dernières publications ; PostgreSQL 19.0 de CNPG, Carnet, k3s), constats gosu suivant la nouvelle empreinte sans prolongation ; rien de relivré, rien de poussé. Arrêts C-6a à C-6c (`docs/pilotage/attente-plancher.md`). Échéance la plus proche inchangée : 2026-12-19.
- 2026-12-17 — PO (« applique la préversion, prolonge l'exception ») : `K3S_IMAGE` = v1.37.4+k3s1 (préversion, `sha256:df13d70f…`) ; quatre exceptions reportées sur elle avec leurs dates d'origine, huit retirées (dont pion/dtls, corrigé) ; gosu prolongée au 2026-12-26 par un champ `arbitrage` que le juge des images borne à une prolongation d'un délai (autotest, mutants M-03b-arbitrage-1 et 2 tués) ; plancher vert, première échéance le 2026-12-26. Branche `correctif/k3s-v1.37.4-gosu`.
- 2026-12-17 — Grappe livrée relevée sur k3s v1.37.4+k3s1 (préversion, accord du PO « oui », données fictives perdues), `main` = `3a8f54a` (branche `correctif/k3s-v1.37.4-gosu` fusionnée sous A2). Nœud avant : v1.37.3+k3s1 ; après : v1.37.4+k3s1. Chemin de la story 4.6, comme en L.5 : accès coupés ; `--preuve` (proposition `88e94a45-…`, 64 entrées, génération 2) ; grappe arrêtée (`--arreter`) le temps du gate `terrain` sur sa grappe éphémère en v1.37.4 (vert, détruite par lui) ; `--detruire` (Garage de sauvegarde `kz-sauvegardes-livre` et kit gardés, non touchés hors du harnais) ; `--reconstruire` vert (OpenBao restauré avant la base, base en génération 3 depuis la 2, preuve relue intacte, 64 entrées, flux critiques, journaux propres, génération 3 restaurable). Secrets d'applications de la livraison précédente, chiffrés vers la clé age détruite, **mis de côté** (`secrets-chiffres.avant-releve-k3s-2026-12-17`, rien supprimé) et retirés à neuf. Arrêt C-6a appliqué : `docker tag kongruenz-applications/taginy-api@sha256:1ba3fdef… kongruenz-applications/taginy-api:0e856aec5fdb…` ; c'est une **relivraison sur une grappe neuve** (source `applications` non épinglée), pas une demande sur une grappe épinglée : la relivraison par le harnais (`livrer-applications.sh`, garde L5-5 passée) est admise, la grappe étant reconstruite par accord du PO. Taginy (API corrigée `sha256:1ba3fdef…`, qui tourne pour la première fois en grappe) et Carnet livrées et en santé, piles `0.1.0-g3a8f54a8551d`. Gate `applications` (`livrer-applications.sh --etat`) vert après `l5`. Gate `l5` vert (demandes `6b2b209a-…`, `bfd52f59-…`, `44710be6-…`). Constat, cause non établie (charge du poste ou préversion, aucun point de comparaison en v1.37.3) : l'opérateur CNPG a perdu son bail par lenteur de l'API (3 redémarrages : deux vers 08:49 UTC pendant la livraison des applications, où taginy-api a aussi redémarré une fois, `PoolTimedOut`, et Carnet deux fois ; le troisième à 09:03:07 UTC, pendant l'étape 3 du gate `l5`) ; le journal de k3s montre des « Slow SQL » de kine à 09:02–09:03 UTC ; la Kustomization de Carnet a rougi un intervalle (webhook CNPG sans point d'accès) puis s'est rétablie seule avant le délai de l'exécutant. L'`OOMKilled` de l'import du royaume (L5-1 d) ne s'est pas reproduit. Grappe finale : `/pret` 200, toutes les Kustomizations et HelmReleases prêtes, source `applications` épinglée sur `3a8f54a`. Aucun code changé, rien poussé.
- 2026-12-20 — Signal (avis de sécurité, base Trivy via le gate plancher rejoué par le pilote sur `main` `82af51d`, rouge sur les images seules) : hautes de BusyBox (8 et 6 images), de libexpat1 (Carnet) et de Go stdlib (OpenBao 2.7.3), aucune critique nouvelle. Mainteneur sécurité, `correctif-securite`, branche `correctif/images-2026-12-20` : décision du PO « Retirer gosu » appliquée (image dérivée `deploiement/images/plancher-pg/Containerfile`, construite par `harness/image-plancher-pg.sh` depuis `PLANCHER_PG_BASE` = tag courant `sha256:8b91ad9f…`, sans gosu, busybox 1.38.0-r13, `USER postgres`, analysée par le plancher à la place de l'officielle ; image absente du poste → rouge sans tirage, mutant M-03b-gosu-1) ; 31 constats gosu retirés ; site de Taginy reconstruit au même commit (`sha256:8709c84b…` → `sha256:dbf8d54f…`, busybox 1.37.0-r35), étiquette du commit laissée sur l'empreinte livrée ; 17 constats datés au 2027-01-19 (alpine:3.25 constructeur, Flux, Redis de Taginy, OpenBao 2.7.3, Carnet). OpenBao 2.7.4 publiée le 2026-12-17 : ne garde que CVE-2026-124747 (Trivy), montée laissée à l'arrêt C-7b. Constat : k3s v1.37.4+k3s1 épinglée (`sha256:df13d70f…`) est la publication stable (`prerelease: false`, 2026-12-16T18:11Z, même empreinte), action « remplacer la préversion » faite sans relivraison ; mentions corrigées dans `versions.env` et les raisons d'exception. Gates sur `3f39738` : `run-plancher.sh` 🟢 (0), `verify.sh` 🟢 (0), `autotest-plancher.sh` 🟢 (0), `run-mutants.sh` 🟢 (0 ; 119 tués sur 119, M-03b-gosu-1 compris ; un premier passage de `ci.sh` a rougi au gate `mutants`, code 4, plafond de 5 mutants par règle dépassé sur R-LETTRE-5 : mutant renommé sur la règle R-03b-gosu), `ci.sh` complet 🟢 (0 ; services, terrain, l5 et reconstruction non joués). Rien relivré sur `kongruenz-livre`, rien poussé ni fusionné.
- 2026-12-20 — PO : 16 stories acceptées, « clos la tranche » ; phase D ouverte, tag de clôture après fusion du correctif des images sur CI complète verte.
- 2026-12-20 — Clôture de la tranche : fusion de `correctif/images-2026-12-20` sous A2, `bash harness/ci.sh` 🟢 sur `main` (`2191b8e`, services non joué) ; tag `tranche-1` posé sur ce commit de registre et poussé avec `main` à la demande du PO. Suite : porte `release` « OS d'entité » (branche `cadrage/os-entite`).
- 2026-12-20 — Analyste : brief de l'OS d'entité v0.1, attend validation du PO.
- 2026-12-20 — PO : brief de l'OS d'entité validé (v0.2), options recommandées de Q1 à Q10 ; suite : Product Manager.
- 2026-12-20 — Product Manager : PRD de l'OS d'entité v0.1, attend validation du PO.
- 2026-12-20 — PO : PRD de l'OS d'entité validé (v0.2), options recommandées de QP1 à QP6 ; suite : Architecte.
- 2026-12-20 — Architecte : architecture de l'OS d'entité v0.1, attend validation du PO.
- 2026-12-20 — Porte `release` « OS d'entité » ouverte (tranche close au tag `tranche-1`), phase A. PO : architecture validée (v0.2), ADR-022 accepté, A-2, A-3, A-5 acceptés, options recommandées de QA-1 à QA-5 ; suite : Scrum Master.
- 2026-12-20 — Scrum Master : stories de l'OS d'entité v0.1, attend le Validateur.
- 2026-12-20 — Validateur : verdict PASS sous conditions sur les stories de l'OS d'entité (`docs/conception/os-entite/05-validation.md`, fidélité 100/100 ; conditions C-1 à C-7, dont C-2 au PO ; QS-1 tranchée par le PO ; corrections mécaniques M-1 à M-7) ; suite : Scrum Master v0.2.
- 2026-12-20 — Scrum Master : stories v0.2 (conditions C-1 à C-7 levées ; C-1 et C-2 tranchés par le PO), attend la revalidation.
- 2026-12-20 — Validateur : revalidation v0.2, verdict PASS (`docs/conception/os-entite/05-validation.md`, « Revalidation v0.2 » ; fidélité 100/100 ; C-1 à C-7 levées, F-1 à F-8 traités ; QS-2 tranchée par le PO, aux deux actes ; corrections mécaniques N-1 à N-8 ; constats non bloquants F-9 à F-12) ; les 11 stories à « Agent IA Ready, attend le pilotage » ; suite : le superviseur valide le passage au pilotage.
- 2026-12-20 — Pilote : constats F-11 et F-12 du Validateur levés (arbitrages C-1, QS-1, QS-2 au registre ; codes `titre_deja_ouvert` et `organe_inadmis` ajoutés à l'architecture § 9.2) ; suite : pilotage (phase A bis).
- 2026-12-20 — Pilotage : plan de la release OS d'entité, attend le choix du barreau (`docs/pilotage/plan-os-entite.md` : 11 stories, cinq vagues, barrières B0 à B5, 48 tours dont 43 sur le chemin critique, 58 avec la réserve ; palier B recommandé ; F-9 et F-10 proposés sans scission d'avance ; Scrum maintenu proposé). Rien poussé.

## Points « à confirmer » (lettre de mission, critère 9)

| Point | Source attendue | État |
|---|---|---|
| Kustomize pour l'infrastructure, Helm pour l'applicatif, déjà tracé dans Sluis | ADR de Sluis lus à `f72635a` : non trouvé (Helm seulement pour Keycloak, ADR-041) ; tenu par la directive du PO du 2026-12-12 (ADR-018) | tranché par le PO |
| Lecture du « motif fractal » (base, composants, instance à chaque échelle) | ADR-018, RFC phases E et F | tranché : ADR-018 signé par le PO le 2026-12-12 |
| Verrouillage d'objets du stockage de preuves (Garage) | documentation Garage | à confirmer |
| Procédure de restauration d'OpenBao | documentation OpenBao (`bao operator raft snapshot restore -force` sur un nœud neuf), lue le 2026-12-14 ; gate `reconstruction` du 2026-12-14 : après l'instantané, OpenBao se scelle, s'ouvre par les parts de l'instantané, et son jeton racine est celui de l'instantané | prouvé (gate `reconstruction`) |
| Procédure d'archivage et de restauration de CloudNativePG | `docs/src/recovery.md` et annexe B (`appendixes/backup_barmanobjectstore.md`) à l'étiquette v1.31.0, lues le 2026-12-14 : `bootstrap.recovery.source` vers `externalClusters[].barmanObjectStore` ; un cluster restauré refuse d'archiver dans un chemin non vide (« Expected empty archive ») : `serverName` distinct par génération ; l'interface native est **dépréciée depuis 1.26, retirée en 1.32.0** (1.31 en est la dernière version mineure) ; champs vérifiés par `kubectl explain` sur le CRD 1.31.0 installé | prouvé (gate `reconstruction`, 2026-12-14 : au dernier segment et à un instant) ; migration vers le plugin Barman Cloud avant toute montée en 1.32 |
| Glossaire du domaine (SARL, régime SCOP, CAE) | Légifrance, fédérations, ACI ; validation juriste ou fédération | à confirmer |
| Tenue de la tranche sur la machine de 16 Go (poste de sonde : 7 Go visibles) | décision du PO du 2026-12-12 : preuve sur le poste de 7 Go, sans test de charge | tranché (A6) ; 32 et 16 Go non mesurés |
