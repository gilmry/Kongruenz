# Arrêts du fabricant IaC (épopée 4, branche `story/4-terrain`)

Points que le fabricant n'a **pas** tranchés : un point irréversible, une nouvelle brique, un écart à
un ADR ou une hypothèse « à confirmer » dont le travail dépendrait. Chacun donne le contexte, deux
options et une recommandation. Le superviseur les porte au registre (`PROJET.md`, « 🔴 En attente »). Numérotés A-n (avec tiret), distincts des arbitrages du PO (A8, A10, A11…).
Le travail qui n'en dépend pas a continué.

## A-1 — Base du Keycloak de plateforme : quelle base, dans quel espace de noms

> **Retenu par défaut sous le mandat (2026-12-12) : option 1**, appliquée en 4.3 (`keycloak-pg` dans
> `confiance`). Conséquence : l'opérateur CloudNativePG entre dès la story 4.3 (l'import de royaume de
> l'opérateur Keycloak exige une base partagée avec le pod).

- **Contexte.** L'architecture § 8 déclare le flux « Keycloak → PostgreSQL, 5432 » sans dire quelle
  base. Sluis ADR-043 § 5.4 veut « un cluster CloudNativePG propre au Keycloak de plateforme, jamais
  partagé avec les SaaS » ; ADR-041 § 6 veut, pour le Keycloak des SaaS, une base dédiée « dans son
  propre espace de noms ».
- **Ce qui est rendu (provisoire).** Un pod `keycloak-pg` (`cnpg.io/cluster: keycloak-pg`) dans
  `confiance`, et le flux `keycloak-vers-postgresql` interne à cet espace
  (`deploiement/plomberie/flux.yaml`).
- **Option 1.** Base propre au Keycloak de plateforme dans `confiance`, distincte de `os-pg`
  (zone 1). Suit ADR-043 § 5.4 ; une base CNPG de plus à loger dans les 7 Go en 4.3.
- **Option 2.** Un seul cluster CNPG en `donnees`, deux bases. Moins de mémoire, mais un flux de
  zone 2 vers zone 1 et une base partagée entre zones, ce qu'ADR-043 § 5.4 écarte.
- **Recommandation.** Option 1, tracée par un amendement du § 8 (le flux nomme sa base).

## A-2 — Flux absents de la matrice § 8

> **Retenu par défaut (2026-12-12) : option 1.** Flux techniques nommés dans `flux.yaml` et la matrice
> § 8 : opérateur Keycloak → API, instance CNPG → API, opérateur CNPG → instance (8000), import du
> royaume → base de Keycloak. Deux formes de bout nouvelles : cible hors pods (l'API, vue après
> traduction d'adresse sur le nœud:6443) et pod d'espace technique (`cnpg-system`). « Flux → registre
> local » ne touche aucune zone (`flux-system` est hors zones) : aucune politique.

- **Contexte.** Le refus par défaut ferme tout ce qui n'est pas dans `flux.yaml`. Or la matrice § 8 ne
  déclare ni « Flux → registre local » (le contrôleur vit dans `flux-system`, hors des zones), ni les
  flux des opérateurs (CNPG, et éventuellement Keycloak) vers leurs pods, ni des pods vers l'API de
  la grappe. Les zones elles-mêmes n'en ont pas besoin en 4.1 et 4.2 ; les briques de 4.3 et 4.4, si.
- **Option 1.** Amender § 8 : ajouter ces flux nommés (opérateur CNPG → pods `cnpg.io/cluster` 8000
  et 5432, pods d'instance CNPG → API, etc.), puis les déclarer dans `flux.yaml`. `[à confirmer : ports
  exacts des opérateurs à l'installation]`.
- **Option 2.** Laisser les espaces techniques (`flux-system`, `cnpg-system`) hors refus par défaut
  et n'ouvrir, côté zones, que l'entrée depuis eux. Plus simple, moins prouvé.
- **Recommandation.** Option 1 : une ouverture qui n'est pas dans la matrice n'existe pas.

## A-3 — Zones éclatées et fédération : flux entre zones non rendus

> **Retenu par défaut (2026-12-12) : option 2** (hors tranche).

- **Contexte.** Sur `zones-eclatees` (étape 6 de la RFC) et `federation` (étape 7), chaque zone est
  une grappe ; un `namespaceSelector` ne voit pas
  l'autre grappe. ADR-018 § 0 et Sluis ADR-043 § 5.2 annoncent des points d'entrée WireGuard.
- **Ce qui est rendu.** Les flux internes à une zone et ceux du poste ; les trois flux entre zones
  (`os-vers-keycloak`, `os-vers-openbao`, `keycloak-vers-os`) sont signalés « NON RENDU » par le gate
  `rendu`, qui reste vert sur ce point.
- **Option 1.** Ouvrir par `ipBlock` vers l'adresse du point d'entrée WireGuard de l'autre zone,
  déclarée dans `flux.yaml` par substrat. Suppose une brique (WireGuard) hors tranche.
- **Option 2.** Garder zones éclatées et fédération hors tranche (ADR-018 § 6 : rendue, non prouvée) et laisser
  ces flux non rendus jusqu'à l'épopée qui l'outille.
- **Recommandation.** Option 2 pour la tranche ; option 1 tracée dans un ADR à l'éclatement.

## A-4 — Étiquettes et *taints* de nœud (Sluis ADR-043 § 5.6)

> **Retenu par défaut (2026-12-12) : option 1.** Le nœud de poste-k3d porte `kongruenz.coop/zone-1=oui`
> et `kongruenz.coop/zone-2=oui` (`poste-k3d/k3d.yaml`) ; les briques s'y rangent par `nodeSelector`.
> *Taints* et tolérances pour `grappe-k3s` : **pas encore rendus**.

- **Contexte.** ADR-018 § 1 prévoit des étiquettes et *taints* de zone. Sur un nœud k3d unique, un
  *taint* de zone 2 chasserait la zone 1 du seul nœud.
- **Option 1.** Étiquettes de nœud seulement sur `poste-k3d` ; *taints* et tolérances rendus pour
  `grappe-k3s`, non prouvés.
- **Option 2.** Deux agents k3d (un par zone) pour prouver les *taints* ; coûte de la mémoire.
- **Recommandation.** Option 1. **Non fait en 4.2** : ni étiquettes ni *taints* ne sont encore rendus.

## A-5 — Outils absents du poste : `sops` et `age`

> **Tranché par le PO (A11, 2026-12-12) : option 1**, binaires installés et épinglés (`versions.env`).

- **Contexte.** La story 4.3 chiffre les secrets de dev par SOPS avec une clé age de test (Sluis
  ADR-043 § 5.5 : un destinataire par zone). Ni `sops` ni `age` ne sont installés.
- **Option 1.** Installer les binaires officiels épinglés (`versions.env`), téléchargés au montage.
- **Option 2.** Secrets de dev générés dans la grappe par un Job, sans SOPS, pour la tranche.
- **Recommandation.** Option 1 (c'est le chemin de Sluis) ; c'est une nouvelle dépendance d'outil.

## A-6 — Keycloak : chart Helm ou opérateur

> **Retenu par défaut (2026-12-12) : option 1**, et elle tient dans la mémoire (mesures :
> `docs/pilotage/memoire-terrain.md`) : pas de repli.

- **Contexte.** ADR-018 § 2 fait entrer les briques tierces « par leur chart ou manifeste officiel ».
  Sluis ADR-041 § 3 déploie le Keycloak des SaaS par **l'opérateur Keycloak** ; ADR-042 (question D)
  cite l'opérateur pour la zone 2. Le projet Keycloak ne publie pas, à ma connaissance, de chart Helm
  officiel `[à confirmer]`.
- **Option 1.** Opérateur Keycloak (manifestes officiels) : aligné sur Sluis, un pod d'opérateur de
  plus en mémoire.
- **Option 2.** Image officielle en mode dev par un `Deployment` simple : plus léger, s'écarte de Sluis.
- **Recommandation.** Option 1, mémoire mesurée avant ; option 2 seulement si elle ne tient pas.

## A-7 — Poste-k3d : l'origine « poste » — levé, faux constat corrigé

> **Levé le 2026-12-12 (story 4.3).** Le constat de la story 4.1 (« le poste joint n'importe quel
> pod, origine non filtrable ») était une **erreur de mesure** : la sonde du poste essayait les
> NodePort par `nc -z` sur 127.0.0.1, et le mandataire de Docker (port publié sur 127.0.0.1) accepte
> toute connexion TCP même quand rien ne répond derrière. Re-mesuré en HTTP :
>
> - sous le refus par défaut, un pod non déclaré exposé en NodePort ne répond **pas** au poste ;
> - mais l'ouverture déclarée `ipBlock 10.42.0.1/32` **n'ouvrait rien non plus** : en mode
>   `externalTrafficPolicy: Cluster`, le NodePort traduit la source en 10.42.0.1 (adresse du nœud
>   dans le réseau des pods), et kube-router n'ouvre pas un ipBlock pris dans le réseau des pods
>   (constaté ; mécanisme exact `[à confirmer]`) ;
> - avec `externalTrafficPolicy: Local`, la source vue est la passerelle du réseau Docker fixé
>   (172.28.0.1) : l'ouverture `ipBlock 172.28.0.1/32` laisse passer, son absence ferme.
>
> Correction appliquée : `origines.poste` = 172.28.0.1/32 ; tout Service exposé au poste garde la
> source (`externalTrafficPolicy: Local`) ; le gate `terrain` vérifie l'adresse vue, essaie le poste
> en HTTP, et fait la contre-épreuve (ouverture retirée → aucune réponse ; rétablie par Flux → 200).
> L'option 1 (exposition contrôlée par les Services) reste appliquée en plus. La DoD 3 est lue
> littéralement (« entre espaces de noms ») ; les flux du poste sont prouvés en sus. Le commit
> 97a960c (story 4.1) disait l'origine poste « non prouvée » : c'était cette erreur de mesure, et ses
> flux déclarés depuis le poste n'étaient en réalité pas ouverts.
> **Reste pour la story 4.5** : le Service de l'OS exposé au poste devra porter
> `externalTrafficPolicy: Local` (le socle juge aujourd'hui « ClusterIP seulement » pour l'OS).

## A-8 — Archive continue de CNPG : interface native dépréciée ou greffon (story 4.4)

- **Contexte (constaté à la source le 2026-12-12).** La documentation de CloudNativePG 1.31
  (`docs/src/backup.md`, annexe `backup_barmanobjectstore.md`) : l'archive native par
  `barmanObjectStore` est dépréciée depuis 1.26 ; **1.31 est la dernière mineure qui la porte**, elle
  disparaît en 1.32. Le remplaçant, le greffon Barman Cloud (v0.16.0, 2026-11-09), demande
  cert-manager, ou des certificats fournis à la main (`intro.md`, « Requirements »). cert-manager serait
  une brique de plus ; Sluis ne la cite nulle part (ADR-026 dit « archivage continu des WAL vers S3 »
  sans dire comment).
- **Option 1.** Interface native sur CNPG 1.31 épinglé (aucune brique de plus), en sachant qu'il
  faudra migrer avant toute montée en 1.32.
- **Option 2.** Greffon Barman Cloud dès la tranche, avec cert-manager (brique de plus, mémoire) ou
  des certificats faits main (procédure de plus à tenir).
- **Recommandation.** Option 1 pour la tranche, la migration tracée comme dette datée ; l'option 2
  décidée par un ADR avant 1.32.
- **Appliqué provisoirement (2026-12-12, story 4.4)** : option 1, la seule qui n'ajoute aucune brique ;
  réversible. CNPG l'annonce à chaque sauvegarde (« deprecated and will be completely removed in
  CloudNativePG 1.32.0 »). La décision reste au PO. *Ce choix ne m'appartient pas : la story 4.4 l'écrit en option 1
  parce qu'elle n'ajoute aucune brique, réversible à la montée de version.*

## A-9 — OpenBao scellé : ce que fait Kongruenz (story 4.3, consigne du PO)

- **Contexte.** Consigne du 2026-12-12 : pendant qu'OpenBao est scellé, Kongruenz doit refuser
  d'écrire (aucune entrée non signée). Sur cette branche, le code ne porte pas encore de signataire
  OpenBao (l'OS n'est déployé qu'en 4.5) : le gate prouve seulement qu'OpenBao redémarre scellé et
  ne signe pas tant qu'il ne l'est plus.
- **Consigné pour la story 4.5** : un test qui écrit une commande pendant qu'OpenBao est scellé et
  constate le refus (aucune entrée, aucune entrée non signée).

## Écarts relevés, sans décision demandée

- **Images des briques et plancher Trivy (2026-12-12)** : chaque image prise à sa dernière
  publication stable constatée à la source et épinglée par empreinte ; quand plusieurs publications
  stables existent, celle qui corrige le plus (k3s v1.37.3 : 9 failles critiques ou hautes
  corrigeables, contre 18 en v1.36.7 et 22 en v1.35.11 ; Flux v2.10.2). Les failles restantes, déjà
  corrigées en amont mais dans aucune publication de la brique, sont des constats datés de
  `deploiement/exceptions-images.yaml` (7 jours pour une critique, 30 pour une haute). Le CLI Flux
  v2.10.1 reste disponible dans `~/.local/bin/flux-v2.10.1` pour les autres copies du dépôt.
- **Identifiants d'archive lus au démarrage de l'instance (4.4)** : un secret `os-pg-archive` changé à
  chaud ne change pas l'archive tant que le pod n'est pas redémarré (constaté : de faux identifiants
  posés à chaud, l'archive continue de réussir ; après redémarrage, `AccessDenied`). Une rotation des
  identifiants d'archive demande donc un redémarrage de l'instance ; mécanisme de rechargement de
  CNPG non lu dans sa documentation `[à confirmer]`. Le gate redémarre l'instance après chaque
  changement.
- **Garage (4.4)** : pas de dépôt Helm publié, le chart est pris dans l'archive des sources de
  l'étiquette v2.6.0 (empreinte dans `versions.env`). Secret RPC fourni par SOPS (`existingRpcSecret`)
  pour que le chart n'en tire pas un lui-même. Verrouillage d'objets (ajout seul, R4) non trouvé dans
  la documentation de la v2.6.0 `[à confirmer]` : le bucket `preuves` n'est pas en ajout seul.
- **Bucket `preuves` (4.4)** : créé avec sa clé propre ; la copie du dernier hachage de la chaîne
  d'audit y sera écrite côté noyau (hors de cette branche).
- **Opérateur Keycloak et politique réseau (4.3)** : l'opérateur pose d'office une NetworkPolicy
  `keycloak-network-policy` qui ouvre 8080 et 9000 à tout espace de noms (constaté). Coupée par
  `spec.networkPolicy.enabled: false` (champ du CRD vendu) ; le gate `terrain` refuse désormais toute
  politique posée dans une zone hors de `flux.yaml`.
- **Déverrouillage d'OpenBao, écart de substrat.** Sur poste-k3d, sans KMS, OpenBao redémarre scellé
  et se déverrouille par `harness/deverrouiller-openbao.sh` : parts (une, seuil 1) et jeton racine de
  test chiffrés par age vers la clé de test de la zone 2, dans `deploiement/poste-k3d/local/`
  (ignoré par git). En production, Sluis prévoit le déverrouillage automatique par le KMS
  d'OVHcloud (Sluis ADR-017 § 7). Stockage : raft intégré, un nœud, sur volume persistant (pas de
  mode dev). Instantané (`bao operator raft snapshot save`, documenté pour raft) pris après la
  création de la clé de transit ; il rejoint le bucket « sauvegardes de la confiance » en 4.4, jamais
  avec les parts. Restauration : `bao operator raft snapshot restore` (documentée), **non jouée** ;
  sa preuve est la story 4.6 `[à confirmer]`. Après une rotation de clé : instantané à reprendre ;
  aucune rotation n'est jouée dans la tranche.
- **Secrets d'amorçage non versionnés.** Le chemin de Sluis met les secrets chiffrés par SOPS dans
  Git. Ici, les valeurs (fictives) sont tirées au hasard à chaque levée, chiffrées aussitôt vers la clé
  de test de leur zone (une clé par zone, Sluis ADR-043 § 5), poussées dans l'artefact OCI et
  déchiffrées par Flux ; rien de chiffré n'est versionné, car la clé de test est jetable. La story 4.6
  (reconstruction depuis un poste vierge) devra dire quels secrets chiffrés vivent dans Git et vers
  quelles clés (les vraies clés age sont hors tranche).
- **Budget mémoire par famille.** Le plafond du poste (6 Gi de limites en tout, inchangé) est réparti
  selon la mesure : `confiance` 2,5 Gi (OpenBao, opérateur Keycloak à 450 Mi imposés par son
  manifeste, Keycloak à 768 Mi, sa base), `os` et `donnees` 1,5 Gi, `applicatifs` 512 Mi.
- **Ressource Keycloak.** `startOptimized: false` (l'image officielle n'est pas pré-construite) ;
  contexte de sécurité donné par `unsupported.podTemplate`, seule voie de la ressource.
- **Royaume de test.** Le client « personne » accepte le mot de passe direct pour que le gate mesure
  un jeton sans navigateur [hypothèse à valider : à retirer hors dev]. L'URL de déconnexion
  back-channel vers l'OS est rendue, non jouée (l'OS arrive en 4.5 ; nom de son Service
  `[à confirmer]`).
- **Réseau Docker de poste-k3d fixé** (172.28.0.0/16) : l'API vue par les politiques est l'adresse du
  nœud serveur ; le gate vérifie qu'elle est celle déclarée.

- **Familles en espaces de noms (A8, validé par le PO le 2026-12-12).** `os`, `donnees`,
  `applicatifs` (zone 1) et `confiance` (zone 2), étiquetés `kongruenz.coop/zone: z1|z2`. La zone 3
  n'a pas d'espace de noms : le bucket Garage des preuves la représente (story 4.4). Les dossiers
  `zone-N` restent l'unité des Kustomizations Flux. Six substrats, alignés sur les sept étapes de la
  RFC : `poste-k3d`, `vps-k3d`, `vps-k3s`, `grappe-k3s`, `zones-eclatees`, `federation` ; seule
  l'instance `poste-k3d × dev` est levée. L'historique n'est pas réécrit : les stories 4.1 et 4.2
  commitées avant portent l'ancien découpage par zone, corrigé par le commit suivant.

- **Délai d'inscription d'un pod neuf** `[à confirmer]`. Un flux déclaré a été refusé une fois à
  1 s du départ de la sonde (os-pg → garage) ; un passage sans délai et deux avec 15 s d'attente
  ont été propres. Cause supposée : kube-router n'inscrit l'IP d'un pod neuf dans ses ensembles
  qu'après un court délai (non vérifié). Fermé pour cette entrée ; rien ne montre que la sortie
  Internet d'un pod neuf est fermée pendant la même fenêtre (la sonde Internet tourne en dernier).
  Les sondes attendent 15 s ; le jugement n'est pas assoupli.
- **Test d'anti-affaiblissement en Python** (PyYAML) et non en Rust (`serde_yaml`) comme l'écrit
  l'architecture § 5 : imposé par la lettre de mission (pas de nouvelle dépendance Cargo). Le § 5 est
  à amender ; il n'est pas modifié ici.
- **Arborescence** : celle d'ADR-018 remplace celle du § 5 ; même remarque.
- **Sluis n'a pas de fichier de versions** (vérifié au commit f72635a) : `deploiement/versions.env`
  n'épingle que les versions **constatées** sur le poste.
- **Adresse du poste vue des pods** : 172.28.0.1/32 (passerelle du réseau Docker fixé, Service en
  `externalTrafficPolicy: Local`), vérifiée à chaque passage du gate `terrain` (A-7).
- **Étiquettes des briques tierces** (`flux.yaml`, bloc `pods`) : constatées en 4.3 pour OpenBao,
  Keycloak, son opérateur, son import de royaume et les instances CNPG, en 4.4 pour Garage ; celles
  de l'OS restent `[à confirmer]` (4.5).
- **Kustomizations Flux par zone et par environnement** (ADR-018 § 4) : écrites en 4.3 pour
  poste-k3d × dev seulement (`deploiement/poste-k3d/flux-dev/`).
