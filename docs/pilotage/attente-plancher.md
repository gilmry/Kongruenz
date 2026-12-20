# En attente — gate plancher (lettre, point 5) et story T.2

Branche `story/T2-plancher`, partie de `main` (`9d54d9f`). Points que le fabricant n'a **pas**
tranchés, chacun avec deux options et une recommandation, et propositions de modification de
fichiers qu'un agent ne modifie pas (registre, ADR). Le superviseur les porte au registre
(`PROJET.md`, « 🔴 En attente »).

## Arrêts

### C-1 · Aucune image du binaire à analyser

La mission supposait une image de `apps/kongruenz-monolith`. Il n'en existe pas : aucun
`Containerfile` ni `Dockerfile` dans les cinq copies de travail, et `run-terrain.sh` ne construit
aucune image (ses pods sont des sondes busybox). La construction de l'image est la story 4.5
(`docs/conception/04-epics-stories.md`, « image analysée, SBOM produit »), et choisir sa base est
une dépendance nouvelle.

Ce qui est posé : le plancher analyse toutes les images épinglées de `deploiement/versions.env`, et
**rougit si un Containerfile apparaît sans que son image soit analysée** (cas de l'autotest).

**Suite (2026-12-12, story 4.5).** Option 1 appliquée : `Containerfile` à la racine, bases épinglées
(`OS_CONSTRUCTEUR_IMAGE` Alpine 3.25, `OS_BASE_IMAGE` distroless « static », `rustup-init` par
empreinte), image construite par `harness/image-os.sh` et analysée dans le bloc `images` avec sa
nomenclature CycloneDX ; tout autre Containerfile rougit toujours (mutant M-R-LETTRE-5-5). Le choix
des bases est à relire par le PO (dépendances nouvelles d'outillage, pas de crate).

- **Option 1 (recommandée).** La story 4.5 écrit le Containerfile, choisit sa base par arbitrage
  (dépendance nouvelle), et branche son image dans le bloc `images` de `run-plancher.sh` ; le garde
  l'y oblige.
- **Option 2.** Écrire dès maintenant un Containerfile minimal pour la seule analyse : choix de base
  sans arbitrage, image jamais déployée, preuve faible. Déconseillé.

Non prouvé : ce que Trivy verra d'un binaire Rust sur une base vide. busybox, sans gestionnaire de
paquets, sort « rien d'analysable » ; une image distroless ou `scratch` pourrait faire de même.

### C-2 · Le rôle `kongruenz_app` manque à la migration du noyau

La migration `0001_audit.up.sql` de la story 1.7 (lue sur `story/1-noyau`, non recopiée) finit par
`GRANT SELECT, INSERT … TO kongruenz_app`. Rejouée par le plancher sur une copie temporaire hors du
dépôt : **rouge** sans ce rôle (« role "kongruenz_app" does not exist ») ; **vert** quand le rôle
existe (montée, descente, montée, schéma et privilèges identiques). Une descente amputée de
`DROP TABLE messages_traites` y a été vue rouge. À la fusion de 1.7, le plancher rougira donc.

- **Option 1 (recommandée).** Le noyau versionne `harness/migrations-prealable.sql`
  (`CREATE ROLE kongruenz_app NOLOGIN;`), que le plancher joue avant les migrations. Les rôles sont
  globaux à la grappe PostgreSQL, hors du schéma d'une base : ils n'ont pas leur place dans une
  migration réversible, et CNPG les déclare ailleurs (rôles gérés).
- **Option 2.** Une migration `0000_roles` (montée `CREATE ROLE`, descente `DROP ROLE`). Le
  `pg_dump` d'une base ne voit pas les rôles : la règle ne prouverait pas sa réversibilité, et une
  descente échouerait tant qu'une autre base garde des droits.

### C-3 · Image PostgreSQL du rejeu

`PLANCHER_PG_IMAGE` est `postgres:18.7-alpine` par empreinte (celle du noyau pour ses tests). La
grappe vise `ghcr.io/cloudnative-pg/postgresql:19.0` (épinglée sur `story/4-terrain`).

- **Option 1 (recommandée).** Garder 18.7-alpine (image d'initialisation standard, petite) ;
  rejouer une fois sur l'image de la grappe à la fusion du terrain (`KZ_PG_IMAGE=…`), en notant
  qu'elle n'a pas l'entrée `docker-entrypoint.sh` (initialisation à écrire).
- **Option 2.** Passer tout de suite à l'image de la grappe : fidélité, mais 1,2 Go et une
  initialisation propre au gate.

### C-4 · Failles corrigeables dans les images épinglées : le vert tient à des constats datés

Premier passage de Trivy 0.77.0 le 2026-12-12 (base de vulnérabilités du jour) :

| Image (`deploiement/versions.env`) | Critiques / hautes corrigeables (identifiants) | Où |
|---|---|---|
| `rancher/k3s:v1.35.5-k3s1` (`K3S_IMAGE`) | 4 / 52 (56) | binaires Go : `bin/k3s`, `bin/containerd-shim-runc-v2`, `bin/runc`, `bin/cni` (stdlib, containerd, x/net, x/crypto, grpc…) |
| `busybox:1.37.0@sha256:a7db…` (`SONDE_IMAGE`) | rien d'analysable : Trivy ne reconnaît aucun composant | — |
| `postgres:18.7-alpine@sha256:160c…` (`PLANCHER_PG_IMAGE`) | 1 / 25 (26) | `usr/local/bin/gosu` seul (Go stdlib 1.24.6) ; paquets Alpine 3.25.0 : aucune |

Pistes de correction mesurées le même jour :

- `rancher/k3s:v1.35.11-k3s1` (dernière 1.35 publiée, 2026-12-02) : 20 des 56 restent, **dont 3 des
  4 critiques** (CVE-2026-33186, CVE-2026-135388, CVE-2026-135389) ; aucune nouvelle. La montée
  réduit, elle ne suffit pas. Chaque constat k3s dit si v1.35.11 corrige sa faille.
- `ghcr.io/cloudnative-pg/postgresql:19.0-system-trixie` (image de la grappe, déjà sur le poste) :
  5 hautes corrigeables. Ce n'est pas une image propre non plus.
- gosu : le rejeu lance désormais PostgreSQL `--user postgres` ; `docker-entrypoint.sh` (l. 341-343)
  n'appelle gosu que sous l'uid 0. Le binaire reste dans l'image, donc dans le rapport.

Rien n'a été retiré du périmètre. Chaque faille critique ou haute corrigeable a son **constat
daté** dans `deploiement/exceptions-images.yaml` : une entrée par identifiant **et par image**,
avec les binaires (`paths`), la version corrigée lue dans le rapport, la date du constat et une
échéance au délai du plan 03b § 4 (7 jours pour une critique, 30 pour une haute). Le juge refuse une
échéance plus lointaine. Ce n'est pas une acceptation : à l'échéance, le gate repasse au rouge.

**Sans décision, `ci.sh` repasse au rouge pour tous le 2026-12-19** (constats critiques), puis le
2027-01-11.

- **Option 1 (recommandée).** Corriger ce qui se corrige et laisser le reste échoir au rouge : le
  terrain monte `K3S_IMAGE` en v1.35.11 (36 constats tombent, gate `terrain` rejoué) ; les 3
  critiques restantes de k3s et le gosu de PostgreSQL attendent une publication corrigée. À
  l'échéance, le rouge est le signal attendu ; le PO tranche alors au cas par cas.
- **Option 1 bis.** Sur la même base, l'ADR prévu par 03b § 3 (« accepter, avec date de réexamen »)
  pour les seules failles non corrigeables à l'échéance.
- **Option 2.** Le PO décide par ADR daté (03b § 3, « accepter ») que les images d'outillage du
  poste (substrat k3s, sonde, base jetable du gate) sortent du périmètre bloquant (03b § 1 : « les
  postes des associés » hors périmètre) et passent en rapport de jalon. Déclassement sans échéance :
  il se décide, il ne s'écrit pas comme exception.

Proposition au registre : renseigner `echeance-vulnerabilite: 2026-12-19` dans l'en-tête machine.

### C-5 · Forme des mutants du plancher

Le catalogue n'accepte pas `LETTRE-5` comme `protege` (forme : `SEC-`, `R-`, `FR-`, `ADR-`,
`DoD-n`) : les quatre mutants protègent `R-LETTRE-5`. Et le gate `mutants` ne savait jouer que
`cargo test` : `harness/mutants.py` accepte désormais `tests = ["script:harness/<script>"]`,
script joué dans la copie, rouge s'il sort en erreur, sélection vide s'il n'écrit aucune ligne « ✓ »
(cas tué, vide et introuvable prouvés par l'autotest). Changement réversible, fait sans arrêt.

- **Option 1 (recommandée).** Garder les deux.
- **Option 2.** Ajouter `LETTRE-n` à la forme de `protege`, et renommer.

### C-6 · Signal du 2026-12-16 : nouvelles failles hautes de la base Trivy

Mainteneur sécurité, `correctif-securite`, branche `correctif/images-2026-12-16` (depuis `main`
`8355924`). Hautes seulement, aucune critique nouvelle : CVE-2026-97044, 97047, 97048, 97049, 97053
(Go stdlib, golang.org/x/net), CVE-2026-150246 (shadow), CVE-2026-119586 (sqlite-libs),
CVE-2026-137717 (krb5-libs). Sources officielles vérifiées le 2026-12-16 : publications GitHub et
empreintes des tags aux registres.

- **Montées faites.** `PLANCHER_PG_IMAGE` : le tag `18.7-alpine` pointe une reconstruction (Alpine
  3.25.1) sans la faille krb5, gosu inchangé (ses constats suivent l'empreinte, échéances
  inchangées). Taginy API reconstruite au même commit `0e856aec` par `harness/image-applications.sh`
  (son Dockerfile met les paquets à niveau) : shadow corrigé ; le site garde son empreinte.
- **Constats datés (échéance 2027-01-15).** Flux (trois contrôleurs), opérateur CloudNativePG 1.31.0,
  OpenBao 2.7.3 : dernières publications, tags inchangés. PostgreSQL 19.0 de CNPG : la construction
  courante du tag (`sha256:03e8e859…`) porte encore la faille shadow. Carnet : son Dockerfile ne met
  pas les paquets à niveau et la base `debian:bookworm-slim` courante porte la faille ; la
  correction est dans le dépôt de Carnet. k3s : v1.37.4+k3s1 publiée le 2026-12-16 avec
  `prerelease: true` ; l'arbitrage « attendre la stable » est inchangé.
- **Échéance la plus proche, inchangée** : 2026-12-19 (CVE-2025-68121, critique de gosu ; CVE-2026-135388
  et 135389, critiques de k3s, prolongeables au 2026-12-26 selon la décision du 2026-12-13). Rien
  n'a été prolongé ici. Gosu n'a aucune prolongation décidée : sans décision, `ci.sh` rougit le
  2026-12-19. Pour k3s, v1.37.4+k3s1 existe mais est marquée préversion : au PO de dire si elle
  compte comme « sortie » au sens de la décision du 2026-12-13.

Décisions pour le PO :

- **C-6a · Taginy API sur la grappe livrée.** La nouvelle empreinte n'est ni publiée au registre ni
  livrée (`kongruenz-livre` tourne l'ancienne, sa source est épinglée par une demande consentie).
  Construite et analysée, elle n'a pas encore tourné (ni `terrain` ni `reconstruction` joués). Elle
  n'existe que dans le magasin Docker du poste, sous l'étiquette `0e856aec-correctif-2026-12-16` ;
  l'étiquette du commit reste sur l'ancienne pour que la livraison de `main` ne bouge pas. Avant de
  relivrer depuis ce correctif : `docker tag kongruenz-applications/taginy-api@sha256:1ba3fdef…
  kongruenz-applications/taginy-api:0e856aec5fdb…` (le livreur pousse l'étiquette du commit et
  compare son empreinte à `versions.env`) ; une reconstruction donnerait une autre empreinte.
  **Option 1 (recommandée)** : une demande de relivraison à part, après fusion. **Option 2** :
  attendre la prochaine relivraison prévue.
- **C-6b · PostgreSQL 19.0 de CNPG.** La construction courante du tag (`sha256:03e8e859…`) ne porte
  plus CVE-2026-136270 (glibc) mais garde CVE-2026-150246. **Option 1 (recommandée)** : réépingler
  quand une construction corrige aussi shadow (une seule bascule des quatre bases CloudNativePG).
  **Option 2** : réépingler dès maintenant (quatre manifestes et `versions.env`, PostgreSQL redémarré
  à la prochaine relivraison).
- **C-6c · Carnet.** **Option 1 (recommandée)** : correction dans le dépôt de Carnet (mise à niveau
  des paquets dans `docker/Dockerfile`, comme Taginy), puis reconstruction et réépinglage ; elle
  lèverait aussi les cinq constats Debian du 2026-12-12. **Option 2** : attendre une base
  `debian:bookworm-slim` reconstruite.

### C-7 · Signal du 2026-12-20 : BusyBox, expat et Go ; fin de gosu

Mainteneur sécurité, `correctif-securite`, branche `correctif/images-2026-12-20` (depuis `main`
`82af51d`). Gate `plancher` rejoué par le pilote le 2026-12-20 : rouge sur la seule partie images.
Hautes seulement, aucune critique nouvelle : CVE-2026-124747 et CVE-2026-38754 (BusyBox : busybox,
busybox-binsh, ssl_client), CVE-2026-113351, 115506, 117610, 118370, 137992 (libexpat1 de Carnet),
CVE-2026-97050 (Go stdlib d'OpenBao 2.7.3). Sources officielles vérifiées le 2026-12-20 : publications
GitHub, empreintes des tags aux registres (`docker buildx imagetools inspect`), Trivy 0.77.0 avec la
même commande que le plancher.

- **Gosu retiré (décision du PO du 2026-12-20, « Retirer gosu »).** L'exception critique
  CVE-2025-68121 échoyait le 2026-12-26 sans prolongation possible, et le tag `18.7-alpine`
  (`sha256:8b91ad9f…`, construit le 2026-12-16) porte toujours gosu 1.20 sur Go stdlib v1.24.6. Le
  gate migrations rejoue désormais sur une image dérivée : `deploiement/images/plancher-pg/Containerfile`,
  construite par `harness/image-plancher-pg.sh` depuis `PLANCHER_PG_BASE` (empreinte suivie sur le tag
  courant), sans `/usr/local/bin/gosu`, paquets Alpine mis à niveau (busybox 1.38.0-r13), `USER
  postgres`, étiquette locale `PLANCHER_PG_IMAGE` jamais tirée (`--pull never`). Le plancher la
  construit et l'analyse à la place de l'image officielle ; Trivy du 2026-12-20 : aucune faille
  critique ou haute corrigeable. Les 31 constats gosu sont retirés, sans objet.
- **Montée faite.** Site de Taginy reconstruit au même commit `0e856aec` (son Containerfile met les
  paquets à niveau ; Alpine 3.24 publie busybox 1.37.0-r35) : `sha256:8709c84b…` → `sha256:dbf8d54f…`,
  aucune faille critique ou haute corrigeable. Elle n'existe que dans le magasin Docker du poste, sous
  l'étiquette `0e856aec-correctif-2026-12-20` ; l'étiquette du commit reste sur l'empreinte livrée.
- **Constats datés (échéance 2027-01-19).** `alpine:3.25` (constructeur de l'OS, absent de l'image
  livrée ; le tag reconstruit, `sha256:deacde40…`, porte encore busybox 1.38.0-r9) ; Flux (trois
  contrôleurs, dernières publications, tags inchangés) ; Redis 7.4.12 de Taginy (dernière de la branche
  7.4, tag inchangé) ; OpenBao 2.7.3 (C-7b) ; Carnet (C-7c). 17 entrées, une par identifiant et par image.
- **k3s.** v1.37.4+k3s1, épinglée le 2026-12-17 comme préversion, est la publication stable depuis le
  2026-12-16T18:11Z (GitHub, `prerelease: false`) et le tag pointe la même empreinte
  (`sha256:df13d70f…`) : la règle « publication stable seulement » est tenue sans relivraison.

Décisions pour le PO :

- **C-7a · Site de Taginy sur la grappe livrée.** Comme C-6a : la nouvelle empreinte n'est ni publiée
  ni livrée, et n'a tourné ni en `terrain` ni en grappe. Avant de relivrer depuis ce correctif :
  `docker tag kongruenz-applications/taginy-site@sha256:dbf8d54f…
  kongruenz-applications/taginy-site:0e856aec5fdb…` ; une reconstruction donnerait une autre empreinte.
  **Option 1 (recommandée)** : une demande de relivraison à part, après fusion. **Option 2** : attendre
  la prochaine relivraison prévue.
- **C-7b · OpenBao 2.7.4.** Publiée le 2026-12-17 (chart 0.30.9, même jour) ; Trivy du 2026-12-20 n'y
  voit plus que CVE-2026-124747 (busybox 1.38.0-r9, Alpine 3.25.1) : elle lève CVE-2026-97050,
  CVE-2026-38754 et les constats OpenBao des 12 et 16 décembre. La montée change une brique livrée
  (OpenBao restauré depuis son instantané à la reconstruction). **Option 1 (recommandée)** : une montée
  sur sa propre branche (`OPENBAO_IMAGE` et chart par empreinte), gates `terrain` et `reconstruction`
  rejoués, puis relivraison sur accord. **Option 2** : rester en 2.7.3 jusqu'à la plus proche échéance de
  ses constats (2027-01-11), puis monter.
- **C-7c · Carnet.** Les cinq failles libexpat1 s'ajoutent au constat shadow de C-6c, même cause : le
  Dockerfile de Carnet (dépôt `rmm`) ne met pas les paquets à niveau. **Option 1 (recommandée)** : la
  correction de C-6c dans le dépôt de Carnet (mise à niveau des paquets dans `docker/Dockerfile`), puis
  reconstruction et réépinglage ; elle lèverait les deux séries. **Option 2** : attendre une base
  `debian:bookworm-slim` reconstruite.

## Propositions (fichiers qu'un agent ne modifie pas)

- **P-1 · Registre, tableau des gates.** Ligne `plancher` : « secrets · deny · SBOM · images ·
  migrations », avec le nombre de constats datés en cours ; ligne `harnais` ; ligne nouvelle
  `a-confirmer` (`bash harness/run-a-confirmer.sh`).
- **P-2 · Registre, backlog.** Ligne « T.2 Revue des points marqués » : inventaire posé
  (`docs/pilotage/a-confirmer.md`), gate `a-confirmer` dans `ci.sh` ; reste continue jusqu'à 4.6.
- **P-3 · Registre, section des points marqués.** Garage : « confirmé : Garage n'a pas de
  verrouillage d'objets (S1, page datée de 2022) » ; OpenBao et CNPG : « en partie » (S3, S4).
- **P-4 · Registre, journal.** L'écart « analyse des images et migrations réversibles au plancher »
  (revue de conformité du 2026-12-12) est comblé, sous C-1 à C-4.
- **P-5 · PRD § 7.6 et architecture § 5.** Lever les marquages sur le contrôleur de politiques
  réseau de k3s (S2 et gate `terrain`) et sur le TLS fourni par CNPG (S5).
- **P-6 · ADR-018 § 0.** Le bucket des preuves « en ajout seul » ne peut pas reposer sur le
  verrouillage d'objets de Garage (S1). Amender : l'ajout seul vient des droits des identifiants
  (une clé d'écriture sans suppression, propriété de Garage **non vérifiée** ici), ou la zone 3
  attend un stockage qui verrouille (piste OVH de la synthèse, non lue).
- **P-7 · `SECURITY.md`.** Accusé de réception « 5 jours ouvrés » contre « 7 jours » au plan 03b § 6 :
  aligner l'un sur l'autre.
- **P-8 · Story 4.4.** CNPG 1.31 est la dernière version mineure qui porte l'archive Barman Cloud
  native, retirée en 1.32.0 (S4) : écrire l'archive avec le greffon Barman Cloud dès la tranche.

## Pour le superviseur

- Toute fusion qui apporte un nouveau marquage « à vérifier » (forme exacte : voir
  `harness/run-a-confirmer.sh`) rougit le gate `a-confirmer` tant que sa ligne n'est pas ajoutée à
  l'inventaire. C'est voulu.
- La fusion de `story/4-terrain` ajoute les images des briques (OpenBao, Keycloak, opérateurs CNPG,
  PostgreSQL 19, Flux) au plancher : elles seront analysées et bloquantes sans autre changement.
