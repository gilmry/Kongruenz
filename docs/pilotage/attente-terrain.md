# Arrêts du fabricant IaC (épopée 4, branche `story/4-terrain`)

Points que le fabricant n'a **pas** tranchés : un point irréversible, une nouvelle brique, un écart à
un ADR ou une hypothèse « à confirmer » dont le travail dépendrait. Chacun donne le contexte, deux
options et une recommandation. Le superviseur les porte au registre (`PROJET.md`, « 🔴 En attente »).
Le travail qui n'en dépend pas a continué.

## A-1 — Base du Keycloak de plateforme : quelle base, dans quel espace de noms

- **Contexte.** L'architecture § 8 déclare le flux « Keycloak → PostgreSQL, 5432 » sans dire quelle
  base. Sluis ADR-043 § 5.4 veut « un cluster CloudNativePG propre au Keycloak de plateforme, jamais
  partagé avec les SaaS » ; ADR-041 § 6 veut, pour le Keycloak des SaaS, une base dédiée « dans son
  propre espace de noms ».
- **Ce qui est rendu (provisoire).** Un pod `keycloak-pg` (`cnpg.io/cluster: keycloak-pg`) dans
  `z2-confiance`, et le flux `keycloak-vers-postgresql` interne à cet espace
  (`deploiement/plomberie/flux.yaml`).
- **Option 1.** Base propre au Keycloak de plateforme dans `z2-confiance`, distincte de `os-pg`
  (zone 1). Suit ADR-043 § 5.4 ; une base CNPG de plus à loger dans les 7 Go en 4.3.
- **Option 2.** Un seul cluster CNPG en `z1-donnees`, deux bases. Moins de mémoire, mais un flux de
  zone 2 vers zone 1 et une base partagée entre zones, ce qu'ADR-043 § 5.4 écarte.
- **Recommandation.** Option 1, tracée par un amendement du § 8 (le flux nomme sa base).

## A-2 — Flux absents de la matrice § 8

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

## A-3 — Fédération : flux entre zones non rendus

- **Contexte.** Sur `federation`, chaque zone est une grappe ; un `namespaceSelector` ne voit pas
  l'autre grappe. ADR-018 § 0 et Sluis ADR-043 § 5.2 annoncent des points d'entrée WireGuard.
- **Ce qui est rendu.** Les flux internes à une zone et ceux du poste ; les trois flux entre zones
  (`os-vers-keycloak`, `os-vers-openbao`, `keycloak-vers-os`) sont signalés « NON RENDU » par le gate
  `rendu`, qui reste vert sur ce point.
- **Option 1.** Ouvrir par `ipBlock` vers l'adresse du point d'entrée WireGuard de l'autre zone,
  déclarée dans `flux.yaml` par substrat. Suppose une brique (WireGuard) hors tranche.
- **Option 2.** Garder la fédération hors tranche (ADR-018 § 6 : rendue, non prouvée) et laisser
  ces flux non rendus jusqu'à l'épopée qui l'outille.
- **Recommandation.** Option 2 pour la tranche ; option 1 tracée dans un ADR à l'éclatement.

## A-4 — Étiquettes et *taints* de nœud (Sluis ADR-043 § 5.6)

- **Contexte.** ADR-018 § 1 prévoit des étiquettes et *taints* de zone. Sur un nœud k3d unique, un
  *taint* de zone 2 chasserait la zone 1 du seul nœud.
- **Option 1.** Étiquettes de nœud seulement sur `poste-k3d` ; *taints* et tolérances rendus pour
  `grappe-k3s`, non prouvés.
- **Option 2.** Deux agents k3d (un par zone) pour prouver les *taints* ; coûte de la mémoire.
- **Recommandation.** Option 1. **Non fait en 4.2** : ni étiquettes ni *taints* ne sont encore rendus.

## A-5 — Outils absents du poste : `sops` et `age`

- **Contexte.** La story 4.3 chiffre les secrets de dev par SOPS avec une clé age de test (Sluis
  ADR-043 § 5.5 : un destinataire par zone). Ni `sops` ni `age` ne sont installés.
- **Option 1.** Installer les binaires officiels épinglés (`versions.env`), téléchargés au montage.
- **Option 2.** Secrets de dev générés dans la grappe par un Job, sans SOPS, pour la tranche.
- **Recommandation.** Option 1 (c'est le chemin de Sluis) ; c'est une nouvelle dépendance d'outil.

## A-6 — Keycloak : chart Helm ou opérateur

- **Contexte.** ADR-018 § 2 fait entrer les briques tierces « par leur chart ou manifeste officiel ».
  Sluis ADR-041 § 3 déploie le Keycloak des SaaS par **l'opérateur Keycloak** ; ADR-042 (question D)
  cite l'opérateur pour la zone 2. Le projet Keycloak ne publie pas, à ma connaissance, de chart Helm
  officiel `[à confirmer]`.
- **Option 1.** Opérateur Keycloak (manifestes officiels) : aligné sur Sluis, un pod d'opérateur de
  plus en mémoire.
- **Option 2.** Image officielle en mode dev par un `Deployment` simple : plus léger, s'écarte de Sluis.
- **Recommandation.** Option 1, mémoire mesurée avant ; option 2 seulement si elle ne tient pas.

## Écarts relevés, sans décision demandée

- **Test d'anti-affaiblissement en Python** (PyYAML) et non en Rust (`serde_yaml`) comme l'écrit
  l'architecture § 5 : imposé par la lettre de mission (pas de nouvelle dépendance Cargo). Le § 5 est
  à amender ; il n'est pas modifié ici.
- **Arborescence** : celle d'ADR-018 remplace celle du § 5 ; même remarque.
- **Sluis n'a pas de fichier de versions** (vérifié au commit f72635a) : `deploiement/versions.env`
  n'épingle que les versions **constatées** sur le poste.
- **Adresse du poste vue des pods** (`origines.poste.cidr: 10.42.0.1/32`) : provisoire, à constater
  en 4.1.
- **Étiquettes des briques tierces** (`flux.yaml`, bloc `pods`) : `[à confirmer]` à l'installation
  (4.3, 4.4) ; le test 4.1 les porte sur des sondes.
- **Kustomizations Flux par zone et par environnement** (ADR-018 § 4) : pas encore écrites ; elles
  arrivent avec Flux en 4.3.
