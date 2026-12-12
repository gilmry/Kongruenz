# En attente — story D.1, déploiements d'essai de Taginy et de Carnet

Branche `story/D1-taginy-carnet` (main + terrain 4.3 et 4.4). But du PO : « pour tester un
déploiement, on va tester 2 déploiements, un pour Taginy et un pour Carnet », dans la grappe k3d
locale, en données fictives, laissés levés. Chaque point ci-dessous n'a **pas** été tranché par le
fabricant : il porte deux options, l'option appliquée (la plus proche de la vision) et ce qui la
lèverait. Le superviseur les porte au registre (`PROJET.md`, « 🔴 En attente »).

## Ce qui est posé

- **Images** construites depuis le commit courant de chaque dépôt (`git archive HEAD`, jamais
  l'arbre de travail), étiquetées par ce commit (40 caractères) : `harness/image-applications.sh`.
- **Charts** de niveau 1 sous `deploiement/applicatif/applications/` (socle seul, comme un OS), une
  pile par application (`applicatif/piles/taginy`, `applicatif/piles/carnet`).
- **Plomberie** : un espace de noms par application, étiqueté de sa zone (z1), Pod Security
  « restricted » ; flux déclarés dans `plomberie/flux.yaml` (bloc `applications`) ; chaque
  application a **une** Kustomization Flux qui porte sa plomberie, sa base CNPG, ses secrets de test
  et sa pile (`applicatif/applications/<app>/poste-k3d-dev/`, `poste-k3d/flux-applications/`).
- **Gate `rendu`** étendu (piles, surcharges, plomberie `--application`, instance, autotest).
- **Livraison** : `harness/livrer-applications.sh`, dans `kongruenz-livre` (story 4.5), sans
  toucher à l'artefact ni aux Kustomizations des zones.

## Points

### D-1 · Où vit la plomberie d'une application

La plomberie des zones est appliquée, dans `kongruenz-livre`, depuis l'artefact de la story 4.5
(`kongruenz/deploiement:dev`, `prune: true`). Y pousser celui de cette branche retirerait l'OS de la
4.5 ; y ajouter les espaces des applications ferait posséder les mêmes objets par deux
Kustomizations.

- **Option 1 (appliquée).** Une application porte toute sa plomberie dans sa Kustomization, côté
  brique compris (la politique d'entrée de Garage pour Taginy, dans `donnees`). Le gate `rendu` la
  juge à part : seuls l'espace de l'application et ses ouvertures déclarées, rien d'autre dans un
  espace de famille. Retirer l'application retire tout (cohérent avec Sluis Lite, ADR-019).
- **Option 2.** Les espaces et ouvertures des applications dans la plomberie de la zone 1 ; une
  seule Kustomization par zone, comme ADR-018 § 4 l'écrit pour les familles. Demande un artefact
  commun avec la 4.5.

### D-2 · Le site de Taginy ne tourne pas tel quel sous le socle

`frontend/Dockerfile` de Taginy finit sur `nginx:alpine` : racine, écriture dans `/var/cache/nginx`
et `/var/run`. Pod Security « restricted » et le socle (racine en lecture seule) le refusent.

- **Option 1 (appliquée).** Image dérivée `taginy-site` (`deploiement/images/taginy-site/Containerfile`) :
  les fichiers construits par le Dockerfile de Taginy, au même commit, servis par
  `nginxinc/nginx-unprivileged` épinglé, même configuration de Taginy, port 8080, plus le relais de
  `/api` (ce que Traefik faisait). Image épinglée dans `versions.env` et analysée par le plancher ;
  le plancher accepte un Containerfile qui se déclare par `# plancher: <VARIABLE>` si la variable
  épingle son image par empreinte (cas d'autotest ajouté). Son étiquette est le commit de Taginy,
  mais son contenu dépend aussi de ce Containerfile.
- **Option 2.** Corriger dans le dépôt de Taginy (base non privilégiée), puis retirer l'image
  dérivée. **À faire chez Taginy** dans tous les cas.

### D-3 · L'assistant de Carnet (`mcp-c`) n'est pas déployé

Il demande `command: ["mcp-c"]` sur la même image ; le socle n'a pas de clé de commande.

- **Option 1 (appliquée).** Pas d'assistant dans l'essai : Carnet répond, l'assistant est
  injoignable (`RMM_MCP_URL` absent).
- **Option 2.** Une clé `commande` au socle (nouvelle version du socle, mutant, rendu), ou une image
  dédiée publiée par Carnet.

### D-4 · ClamAV non déployé (facultatif pour Carnet)

Plus d'un gigaoctet de mémoire pour ses signatures, sur un poste de 7 Go partagé.

- **Option 1 (appliquée).** Sans antivirus : un dépôt de preuve est marqué « non analysé », comme sur
  la démonstration hébergée de Carnet.
- **Option 2.** Une brique ClamAV dans l'espace de Carnet (image épinglée, flux déclaré 3310),
  quand la mémoire le permet.

### D-5 · Le Dockerfile de l'API de Taginy n'accepte pas `CARGO_BUILD_JOBS`

- **Option 1 (appliquée).** Constructeur classique de Docker borné à trois processeurs
  (`--cpu-quota`) : cargo lit la borne du cgroup.
- **Option 2.** Ajouter `ARG CARGO_BUILD_JOBS` au Dockerfile de Taginy (**à faire chez Taginy**).

### D-6 · Redis de Taginy

Taginy demande `redis:7-alpine`. Redis 7.4 n'est plus sous licence BSD (RSALv2 ou SSPLv1). L'image
tourne sans persistance voulue (cache et bus d'événements) ; le socle ne permet pas de passer
`--save ""` (pas d'arguments).

- **Option 1 (appliquée).** L'image officielle `redis:7.4.12-alpine` épinglée, celle que Taginy
  déclare ; usage interne d'essai.
- **Option 2.** Valkey (BSD, protocole compatible), à valider avec Taginy.

### D-7 · Bases des applications sans archive

- **Option 1 (appliquée).** Une instance CNPG par application, sans archive vers Garage : données
  fictives, perdues avec la grappe.
- **Option 2.** Archive continue vers un bucket par application, comme `os-pg` (story 4.4).

### D-8 · Accès du poste par port-forward

Les ports de l'hôte de `kongruenz-livre` sont fixés à sa création (31080 à 31082, pris par la 4.5).

- **Option 1 (appliquée).** `kubectl port-forward` relancé en boucle et détaché, sur 127.0.0.1
  (31090 Taginy, 31091 Carnet). Chemin du kubelet : hors politiques réseau, donc aucun flux « poste »
  déclaré pour les applications.
- **Option 2.** Ports de l'hôte et NodePorts déclarés, ce qui demande de recréer la grappe de la 4.5
  (point irréversible pour elle).

### D-9 · Images locales au plancher

Les images construites ne sont publiées sur aucun registre public ; Trivy les lit dans le magasin
Docker du poste.

- **Option 1 (appliquée).** Références `kongruenz-applications/<nom>:<commit>@sha256:…` dans
  `versions.env`, lues localement ; le plancher rougit sur un poste qui ne les a pas construites
  (`bash harness/image-applications.sh` d'abord).
- **Option 2.** Un registre de l'organisation où pousser ces images, et `versions.env` qui le nomme.

### D-10 · Médias de Carnet dans `/tmp`

Le socle ne monte que `/tmp` (64 Mi, perdu au redémarrage).

- **Option 1 (appliquée).** `RMM_MEDIAS_DIR=/tmp/medias` : suffisant pour une démonstration.
- **Option 2.** Un volume persistant au socle, ou un stockage S3 dans Carnet.

### D-11 · Constructeur et site public de Carnet non déployés

Le constructeur (`docker/constructeur.Dockerfile`) et le site public servi par nginx portent le
bandeau « site de démonstration » (`PUBLIC_DEMONSTRATION`). L'essai ne livre que le serveur A
(API, back-office) en mode démonstration (paiement simulé, données fictives).

- **Option 1 (appliquée).** Serveur A seul ; la publication du site n'est pas essayée.
- **Option 2.** Deux images de plus (constructeur, nginx du site), épinglées et analysées, et un
  volume partagé que le socle ne permet pas aujourd'hui.

### D-12 · Règle du plancher « Containerfile non analysé » élargie

Le plancher rougissait sur tout Containerfile du dépôt (la story 4.5 n'y excepte que celui de la
racine). Il accepte désormais un Containerfile dont la première ligne est `# plancher: <VARIABLE>`,
si cette variable de `versions.env` épingle une image par empreinte, que le plancher analyse alors.
Ce n'est pas un affaiblissement : l'image reste analysée ; un Containerfile qui se déclare par une
variable absente reste rouge (cas d'autotest ajouté, joué à chaque CI ; pas de mutant : `autotest.sh` dépasse le délai d'un mutant).

- **Option 1 (appliquée).** La déclaration en tête de fichier.
- **Option 2.** Une liste fermée dans `run-plancher.sh`, comme la 4.5 pour `./Containerfile`. À
  réconcilier à la fusion avec la 4.5, qui modifie la même boucle.

### D-13 · Plafonds mémoire

Deux espaces de plus, chacun plafonné par `plafond-poste` à 1536 Mi de limites : la somme annoncée
par ce composant (6 Gi pour les quatre familles) passe à 9 Gi de limites possibles. Les limites
réellement posées par les applications sont plus basses (≈ 1,3 Gi chacune, tâche d'initialisation
CNPG comprise).

- **Option 1 (appliquée).** Même plafond pour chaque espace, mémoire mesurée à la livraison.
- **Option 2.** Un plafond resserré par application dans `plafond-poste`.

### D-14 · Le smoke reste hors de `ci.sh`

Le gate `applications` demande la grappe de la 4.5 et ≈ 2,5 Go : il est déclaré dans `AGENTS.md`,
joué à la livraison et sur demande (`bash harness/livrer-applications.sh --etat`), pas à chaque
commit.

### D-15 · Taginy sans comptes de démonstration

Au démarrage, l'API journalise « Unable to seed demo users: Validation error: Password must be at
least 10 characters » : le semis de Taginy (`seed_demo_rbac`, `backend/src/main.rs`) pose des mots
de passe de 9 caractères que sa propre règle refuse. Seul le compte administrateur existe
(`admin@taginy.exemple`, mot de passe tiré au hasard, dans le Secret `taginy-secrets`).

- **Option 1 (appliquée).** Entrer par l'administrateur ; le catalogue est vide tant qu'on ne
  l'alimente pas. **À corriger chez Taginy** (mots de passe du semis, ou règle).
- **Option 2.** Semer des données fictives depuis Kongruenz par l'API de Taginy à la livraison.

### D-16 · PostgreSQL 19 de CNPG

Les bases sont des instances CNPG à l'image `POSTGRESQL_IMAGE` du terrain (PostgreSQL 19.0) ;
Taginy et Carnet ne déclarent pas tester cette version. Les migrations des deux passent (104 pour
Carnet, sous un propriétaire non superutilisateur), le smoke le montre ; rien de plus n'est prouvé.

- **Option 1 (appliquée).** PostgreSQL 19, l'image du terrain, une seule à épingler.
- **Option 2.** La version que chaque application teste (16 ou 17), une image de plus par application.

## Entrer dans les applications (aucune valeur ici)

- Taginy, http://127.0.0.1:31090 : administrateur `admin@taginy.exemple` ; mot de passe :
  `KUBECONFIG=~/.local/state/kongruenz-applications/kubeconfig kubectl -n taginy get secret taginy-secrets -o jsonpath='{.data.ADMIN_PASSWORD}' | base64 -d`.
- Carnet, http://127.0.0.1:31091 : l'établissement « pilote » est créé ; la direction
  (`direction@exemple.fr`) s'active par le lien du courriel resté en base (pas de SMTP), valable
  72 h, second facteur obligatoire :
  `KUBECONFIG=~/.local/state/kongruenz-applications/kubeconfig kubectl -n carnet exec carnet-pg-1 -c postgres -- psql -d carnet -tAc "SELECT corps FROM courriel_sortant ORDER BY id DESC LIMIT 1"`.
  Non éprouvé au navigateur.
- Accès coupés (redémarrage du poste) : `bash harness/livrer-applications.sh --acces`.

## Livraison du 2026-12-12

`bash harness/livrer-applications.sh` dans `kongruenz-livre` (réseau 172.27, réécrit sur une copie),
3 min 46 s : images poussées au registre de la grappe à l'empreinte du plancher, secrets tirés et
chiffrés par SOPS vers la clé de la zone 1, bucket Garage `taginy-fichiers` à clé importée, artefact
`kongruenz/applications:dev`, Kustomizations `application-taginy` et `application-carnet` prêtes.
Smoke vert (`--etat`) ; état local hors du dépôt (`~/.local/state/kongruenz-applications`).
Mémoire à la livraison : poste 3,6 Go utilisés, 4,2 Go disponibles ; ensembles de travail ≈ 20 Mo
par serveur applicatif, ≈ 75 Mo par PostgreSQL (pas de Metrics API dans la grappe).

Non prouvé : un dépôt de fichier réel dans le bucket (seule la vérification du bucket au démarrage
l'est) ; un parcours métier au navigateur ; le refus vers Internet distingue mal une politique
d'une absence de route (le refus vers Carnet, nom résolu, est bien la politique).

## Failles relevées

Voir le rapport de la story et `deploiement/exceptions-images.yaml` : chaque faille critique ou
haute corrigeable est un constat daté, **à corriger dans le dépôt de l'application**.
