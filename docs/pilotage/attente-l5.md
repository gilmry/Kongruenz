# Attente de la story L.5 : Sluis Lite de bout en bout sur poste-k3d (ADR-019, Sluis ADR-047)

Ce registre est tenu par le fabricant de la story L.5, au même format que les autres
`attente-*.md`. Chaque entrée donne le contexte, l'option appliquée et les autres options. Aucun
agent ne tranche ici : le PO décide, puis l'entrée passe en « décidé », avec sa date.

**DoD (feuille de route, ligne 2)** : une application déployée après un consentement nommé, chaîne
vérifiée par rejeu ; en vrai, sur la grappe k3d du poste.

**Points de la fiche du 2026-12-15 appliqués** (acceptée par le PO, « tout est accepté, go ») :
n° 1 (L3-5, grappe relevée), n° 2 (E-12, une pile par commit), n° 3 (délai de 900 s), n° 26 (L4-6,
exemple de contrat cohérent). Seuils franchis : premiers faits d'audit `deploiement.demande` écrits
hors des tests et premiers comptes rendus réels de l'exécutant (L.2, L.3, L.4, L.4b ne sont plus
réversibles sans coût), dans la grappe de développement, données fictives.

**Preuve** : gate `l5` (`bash harness/run-l5.sh`, joué par `ci.sh` si `KONGRUENZ_TERRAIN=1`),
contre la grappe livrée `kongruenz-livre`. Passage du 2026-12-16 : voir `PROJET.md`, journal.

**Application choisie : Carnet.** Une seule image (Taginy en a trois, plus Redis et un bucket
Garage à préparer avant l'API), une santé et une page d'accueil déjà jouées par le gate
`applications`, et la plus légère pour un poste de 7 Go. Taginy partage la source `applications` :
elle suit chaque commit autorisé pour Carnet (L4b-10), sans être constatée par l'exécutant.

**Demandes écrites le 2026-12-16** (flux `deploiement.demande`, données fictives) :

| Demande | Commit | Issue |
|---|---|---|
| `800a66cf-9601-4360-9ef9-17c8a0634b9e` | `6594c5c` | `appliquee`, empreinte `sha256:ca7eaed4…`, depuis une source qui suivait `dev` (premier passage) |
| `0030eaae-4366-4ae8-8b22-1cad3d454eca` | `e7cfd52` (jamais publié) | restée `autorisee` (jeton échu, L5-6), puis relancée avec le binaire corrigé : `echouee`, `revision_introuvable` |
| `7c73c4ec-def8-4938-8d2b-b3d5772908ce` | `cc6adf1` | `appliquee`, empreinte `sha256:c9ab2d8e…`, pile `0.1.0-gcc6adf13c8fc` (second passage, vert) |
| `144563d8-48c6-4c02-9709-0f60b9e045a0` | `86552db` (jamais publié) | `echouee`, `revision_introuvable` ; source sur l'étiquette absente, dernier artefact gardé |
| `07396ed2-76f9-4838-a600-7f5ce44b16ec` | `cc6adf1` | `appliquee` (retour au vert ; grappe finale épinglée sur `cc6adf1`) |

Chaque chaîne rejouée par `GET /v1/audit/deploiement.demande/{id}/verification` : intacte, 3
entrées (`Demandee`, `Autorisee`, compte rendu).

## L5-1 — Relever la grappe livrée pour les clients machine de L.3 (fiche n° 1) · [à confirmer] par le PO

**Contexte.** La grappe livrée importait le royaume `kongruenz-tranche` avant L.3 ; l'opérateur ne
réimporte jamais un royaume existant (`--override=false`, E-9), donc ni `deploiement-agent` ni
`deploiement-executant` n'y existaient. Le poste n'a que 7 Go : pas de seconde grappe.

- **Option appliquée** : le chemin du harnais de la story 4.6. `--preuve` (proposition
  `3fb49c86-…`, 38 entrées, génération 1), `--detruire` (Garage de sauvegarde et kit gardés),
  `--reconstruire` (OpenBao restauré avant la base, base restaurée en génération 2 depuis la 1,
  38 entrées relues, chaîne de la preuve intacte, flux 1 à 5, A-9 et journaux propres verts), puis
  `livrer-applications.sh` (Taginy et Carnet). Les deux clients machine délivrent un jeton
  (`deploiement:demander`, nature `agent` ; `deploiement:rendre-compte`, nature `service`).
- **Constats.** (a) OpenBao de la grappe livrée était scellé avant le relevage (pod redémarré) :
  `/pret` 503 ; descellé par `harness/deverrouiller-openbao.sh`. (b) Les bases de Taginy et de
  Carnet vivent dans la grappe sans sauvegarde hors grappe : leurs données fictives sont perdues
  au relevage. (c) Les secrets des applications, gardés chiffrés hors de la grappe
  (`~/.local/state/kongruenz-applications/secrets-chiffres`), visent la clé age de la zone 1 de la
  grappe détruite : `livrer-applications.sh` les aurait « repris » sans voir qu'ils sont
  indéchiffrables. Ils ont été **mis de côté** (`secrets-chiffres.avant-L5-releve-2026-12-15`, rien
  supprimé) et retirés à neuf. (d) À la reconstruction, le premier pod du Job d'import du royaume
  a été tué par manque de mémoire (limite 512 Mio, `OOMKilled`) ; le second a importé le royaume
  (Job `Complete`, import `Done`). À surveiller : la marge de cette limite est mince.
- **Autres options** : portée par défaut et royaume renommé (fiche n° 1, option 2) ; supprimer le
  `KeycloakRealmImport` pour forcer un import (perd les sessions, hors chemin prouvé).
- **Suites proposées** : faire refuser par `livrer-applications.sh` des secrets que la clé de la
  grappe ne déchiffre pas ; sauvegarder hors grappe les bases des applications si leurs données
  doivent survivre (aujourd'hui fictives).

## L5-2 — Une version de pile par commit, exacte et non une plage (fiche n° 2, E-12) · [à confirmer] par le PO

**Contexte.** Toutes les piles d'application étaient poussées en `0.1.0`. Flux garde la pile qu'il
a déjà pour une version donnée (E-12). La `HelmRelease` d'un artefact ne change donc pas d'un commit
à l'autre, la `Kustomization` reste prête, et l'exécutant constate « appliquée » (il ne lit que la
`Kustomization`) sur une pile qui peut être celle d'un autre commit (déduction : le cas fautif
lui-même n'a pas été rejoué en grappe ; le mécanisme est celui observé pour la pile de l'OS en 4.5).
**Non prouvé en grappe pour les applications : corrigé par précaution.**

- **Option appliquée** : chaque commit propre a sa version, `<base>-g<12 caractères du commit>`
  (`version_pile`, `harness/commun.sh`) ; `livrer-applications.sh` empaquette la pile sous cette
  version et **réécrit la `HelmRelease` dans l'artefact** pour l'épingler exactement (comme
  `image.yaml`) ; un arbre modifié reçoit `<base>-modifie.<secondes>`. L'arbre de Git garde
  `version: 0.1.0`. Prouvé en grappe : après l'exécutant, la `HelmRelease` de Carnet tourne
  `pile-carnet 0.1.0-g6594c5c6ca38`, la pile du commit autorisé (gate `l5`, constat « pile de ce
  commit »). Mutant `M-R-L5-2-1`.
- **Écart à la lettre de la fiche** : la fiche disait « plage dans la HelmRelease ». Une plage
  (`>=0.1.0-0`) prend la pré-version la plus haute selon SemVer, qui compare les identifiants
  alphanumériques dans l'ordre lexical : ce serait le commit au plus grand hachage, pas le commit
  déployé. D'où l'épinglage exact.
- **Autres options** : la plage (écartée ci-dessus) ; garder `0.1.0` et retirer le `HelmChart` en
  cache comme le harnais le fait pour l'OS (l'exécutant ne fait pas ce geste) ; faire lire la
  `HelmRelease` par l'exécutant de Sluis (change son constat).
- **Non changé** : la pile de l'OS (`pile-tranche`) garde le geste du harnais (retrait du
  `HelmChart`) ; l'exécutant ne la sert pas.

## L5-3 — kubectl absent du PATH fixe de l'exécutant sur ce poste · [à confirmer] par le PO

**Contexte.** L'exécutant lance `kubectl` avec le PATH fixe `/usr/local/bin:/usr/bin:/bin` (Sluis,
`PATH_TOFU`). Sur ce poste, `/usr/local/bin/kubectl` est un lien cassé vers les outils de Docker
Desktop ; `kubectl` vit dans `~/.local/bin`. L'image `executant` de Sluis ne porte pas `kubectl`
non plus (L4-12 : pas de composition Docker de l'exécutant).

- **Option appliquée** : rien dans Sluis. Le gate `l5` pose `kubectl` à `/usr/local/bin` dans un
  espace de noms de montage privé (`unshare -rm`, montage lié), pour le seul processus de
  l'exécutant ; il le lance directement si un `kubectl` exécutable est déjà dans ce PATH.
- **Autres options** : installer `kubectl` à `/usr/local/bin` (geste root du PO, recommandé pour le
  poste) ; rendre le chemin de `kubectl` configurable dans Sluis (choix de conception de Sluis :
  élargit ce que Sluis lance) ; ajouter `kubectl` à l'image `executant` de Sluis (à faire avant
  M.2 si l'exécutant y tourne en conteneur).

## L5-4 — Publier sans déployer (--publier) · [à confirmer] par le PO

**Contexte.** `publier_artefact` (L.4c) pousse l'étiquette du commit **puis** `dev`. Tant que la
source suit `dev` (toute grappe avant son premier passage de l'exécutant, et après un retour à
`dev`), publier un commit le déploie sans consentement.

- **Option appliquée** : `KZ_PUBLIER_SANS_DEV=1` et `livrer-applications.sh --publier` : seule
  l'étiquette du commit est poussée, `dev` et la grappe ne bougent pas, une révision modifiée est
  refusée. Autotest et mutants `M-R-L5-1-1`, `M-R-L5-1-2`.
- **Portée de la preuve en grappe** : le gate `l5` attend 75 s (plus que l'intervalle de la
  source) puis vérifie que rien n'a été appliqué. Ce contrôle n'a de force qu'au **premier**
  passage, quand la source suivait `dev` (demande `800a66cf-…`, origine restée `dda2fa5` après la
  publication de `6594c5c`). Dès que la source est épinglée (ou vise une étiquette absente), il est
  vide : seul l'autotest tient alors. **Suite proposée** : comparer, au registre, l'empreinte de
  `dev` avant et après la publication.
- **Autres options** : garder une seule publication avec `dev` (fenêtre où Flux applique ce que
  porte `dev`, écart à Sluis ADR-047 § 4) ; ne plus jamais pousser `dev` pour les applications
  (l'amorce du harnais pointerait alors une étiquette absente).

## L5-5 — Après L.5, la source des applications reste épinglée · tranché par le PO le 2026-12-16

**Contexte.** L'exécutant laisse `spec.ref` = `{tag: <commit>, digest: <empreinte>}` sur la source
`applications`. Toutes les applications de cette source suivent (L4b-10 : Taginy est passée au
commit de la demande de Carnet, ce qui était attendu).

- **Option appliquée** : garder. Le chemin du harnais (`livrer-applications.sh` sans option) ne
  déploie plus les applications d'une grappe épinglée : voir le constat ci-dessous. Après L.5, on
  publie (`--publier`) puis on demande et consent.
- **Constat (2026-12-16, `kubectl apply --dry-run=server` de l'amorce sur la source épinglée)** :
  `spec.ref` devient `{"digest":"sha256:…","tag":"dev"}`. L'amorce remet l'étiquette `dev` mais ne
  retire pas l'empreinte, que `kubectl apply` ne connaît pas : la source reste épinglée, et une
  livraison du harnais attend une `Kustomization` prête sur l'ancien artefact sans rien déployer de
  neuf, **en silence** (ses contrôles d'images passent si les images n'ont pas changé).
- **Autres options** : l'amorce du harnais lève l'empreinte et revient à `dev` (contourne le
  consentement en développement) ; l'amorce refuse une source épinglée et renvoie vers
  `--publier` puis une demande (recommandé : ni contournement ni silence) ; une source par
  application (L4b-10, ADR-048).

**Décision du PO du 2026-12-16 (« tout validé »), option recommandée** : l'amorce refuse une
source épinglée. `livrer-applications.sh` (hors `--publier`) lit `spec.ref.digest` de la source
`applications` avant tout geste et s'arrête en rouge, en renvoyant vers `--publier` puis une demande
consentie ; le harnais ne lève jamais un épinglage (`source_epinglee`, `harness/commun.sh`). Autotest
dans `harness/autotest-etiquette.sh`, mutants `M-R-L5-5-1` et `M-R-L5-5-2` tués. Prouvé sur la grappe
livrée le 2026-12-16 : sortie 1 à la garde, `spec.ref` inchangé (`cc6adf1`, même empreinte). Reste
hors de cette garde : la source `deploiement` (terrain), qu'aucun exécutant n'épingle aujourd'hui.

## L5-6 — Le jeton de l'exécutant échoit pendant la réconciliation · corrigé dans Sluis, [à confirmer] par le PO

**Contexte (constaté le 2026-12-16, premier passage du gate `l5`).** L'exécutant obtenait son jeton
machine une fois par processus. Les jetons du royaume vivent 300 s ; le délai de réconciliation est
de 900 s (fiche n° 3). Au chemin rouge, après 900 s d'attente, le compte rendu
`ConstaterEchec(revision_introuvable)` est parti avec le jeton échu : Kongruenz l'a refusé
(401 `jeton_expire`), l'exécutant est sorti en 1 sans rien rendre, et la demande
`0030eaae-4366-4ae8-8b22-1cad3d454eca` est restée « autorisee » (la source, elle, visait déjà
l'étiquette absente). Le même défaut frappe tout chemin vert plus long que 300 s.

- **Option appliquée** : correctif dans Sluis, branche locale `story/L5-jeton-renouvele` (depuis
  `main` `69872b0`), non poussée, non fusionnée : le jeton est gardé jusqu'à son échéance
  (`expires_in` moins 30 s), puis renouvelé ; sans `expires_in`, gardé comme avant. Test rouge
  puis vert (`edge_un_jeton_echu_est_renouvele_avant_le_compte_rendu`) ; le test « un seul jeton
  pour une demande entière » reste vrai quand la demande tient dans la vie du jeton. La fusion sur
  `main` de Sluis est une décision du PO. La demande restée « autorisee » a été relancée avec le
  binaire corrigé : `échec constaté, motif revision_introuvable (constat accepté)`, sortie 2 ; le
  gate `l5` complet a ensuite été rejoué vert avec ce binaire.
- **Autres options** : un jeton neuf pour chaque compte rendu (plus simple, une demande de jeton
  de plus à chaque fois) ; allonger la vie des jetons du client `deploiement-executant` au-delà du
  délai (élargit la fenêtre d'un jeton volé) ; raccourcir le délai sous 300 s (faux
  `reconciliation_echouee`, fiche n° 3).

## L5-7 — Réponses en grappe aux hypothèses de Sluis (L4b-13, attente-l4) · constat

Lues sur la grappe livrée (k3s v1.37.3, Flux v2.10.2), source `applications` et Kustomization
`application-carnet`, pendant et après `sluis executer-demande` ; rapports dans
`harness/rapports/l5/` (non versionné).

| Hypothèse | Réponse en grappe |
|---|---|
| Forme de `status.artifact.revision` visé par étiquette | `<étiquette>@sha256:<hex>` (`dev@sha256:…`, puis `<commit>@sha256:…` après le correctif) |
| … puis épinglé par empreinte | `sha256:<hex>`, sans étiquette ; `empreinte_de_revision_oci` lit les deux formes |
| `spec.ref.digest` accepte l'empreinte | oui : `spec.ref` = `{"digest":"sha256:…","tag":"<commit>"}` (merge), artefact servi à cette empreinte |
| Annotation `org.opencontainers.image.revision` dans `status.artifact.metadata` | présente (`<branche>@sha1:<commit>`, branche avec `/` comprise) ; jsonpath échappé `org\.opencontainers\.image\.revision` lu tel quel par `kubectl` |
| `lastHandledReconcileAt` rendu tel quel | oui, exactement la valeur de l'annotation (`<instant>-<commit>`, puis `…-epingle`), sur la source et la Kustomization |
| `lastAppliedOriginRevision` renseigné pour une source OCI | oui (`<branche>@sha1:<commit>`) |
| Condition `Ready` lue par le filtre jsonpath | oui (`{.status.conditions[?(@.type=="Ready")].status}` → `True`) |
| Correctif `{"spec":{"ref":{"digest":null,"tag":"<commit>"}}}` | accepté : l'empreinte est levée, la source vise l'étiquette (vu au chemin vert et au chemin rouge) |
| Étiquette absente du registre | la source passe non prête (`MANIFEST_UNKNOWN`), garde son dernier artefact ; la Kustomization garde le dernier appliqué |

Aucune hypothèse n'est fausse : rien n'a été corrigé dans Sluis (aucune branche `story/L5-…`).

**Constat de séquence** (journal de la source pendant le chemin vert ; **déduction** pour la
Kustomization : son historique regroupe les passages par contenu et ne départage pas) : dès le
correctif de l'étiquette, la source tire `<commit>@sha256:X` ; la Kustomization, qui suit sa
source, applique alors sans doute X **avant** l'épinglage ; l'exécutant épingle ensuite la même empreinte X et constate. Le contenu
appliqué est celui du commit autorisé, mais pendant quelques secondes la grappe suit une étiquette
(mutable : un commit repoussé remplace son artefact, L.4c). Pas d'arrêt : le constat final porte sur
l'empreinte épinglée.

## L5-8 — Ce que L.5 ne prouve pas · constat

- Maker-checker entre deux personnes (une personne demande, l'autre autorise) : la demande de L.5
  vient de l'agent, autorisée par personne-fictive-1 ; la règle est prouvée par les tests de L.2.
- `reconciliation_echouee`, `chaine_rompue`, `substrat_different`, `depot_non_conforme` et
  `point_irreversible` en grappe ; l'écart audit / grappe après `reconciliation_echouee` (fiche
  n° 4) n'a donc pas été mesuré.
- Taginy n'est pas constatée par l'exécutant (elle a suivi la source, L4b-10).
- Un compte rendu relancé (`doublon`) ; la mémoire de la grappe sous l'exécutant.
- Le gate vert a joué le binaire `sluis` de la branche locale `story/L5-jeton-renouvele` de Sluis
  (`a353c4f`, non fusionnée) : sur `main` de Sluis (`69872b0`), le chemin rouge sort en 1 (L5-6).
  Binaire construit hors du dossier `target/` de Sluis (celui-ci a disparu pendant la session) :
  `KZ_SLUIS_BIN` le désigne.
