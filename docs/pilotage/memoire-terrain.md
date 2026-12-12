# Mémoire du terrain levé — poste-k3d × dev

Mesures du gate `terrain` (`bash harness/run-terrain.sh`), poste de 7 849 Mo de RAM (WSL2).
Mesure brute à chaque passage dans `harness/rapports/terrain/memoire.txt` (non versionné).

## 2026-12-12 — story 4.1 : grappe nue et six sondes busybox

| Mesure | Valeur |
|---|---|
| Image k3s | `rancher/k3s:v1.35.5-k3s1`, un serveur, sans traefik, servicelb ni metrics-server |
| Conteneur `k3d-kongruenz-terrain-server-0` | 520 à 594 Mio selon le passage (`docker stats --no-stream`) |
| Conteneur `k3d-kongruenz-registre` | 7 à 9 Mio |
| Poste pendant le test (`free -m`) | utilisée ≈ 1 900 Mo, disponible ≈ 5 940 Mo |
| Poste au repos, grappe détruite, aucune autre charge du gate (`free -m`) | utilisée 1 703 Mo, disponible 6 146 Mo |

La grappe est mesurée avec les sondes seules (requêtes 10m/16Mi, limites 100m/32Mi chacune) :
c'est le socle, pas la tranche. L'écart « disponible » entre repos et test est d'environ 200 Mo,
alors que `docker stats` attribue ≈ 520 Mio au conteneur serveur : ce compte inclut le cache de pages
du cgroup, d'où la différence `[à confirmer]`. Les briques des stories 4.3 et 4.4 (OpenBao,
Keycloak, CNPG, Garage) n'ont pas été levées : leur coût reste à mesurer `[à confirmer]`.

## 2026-12-12 — story 4.3 : Flux, OpenBao, Keycloak (opérateur) et sa base CNPG

Mesure de fin du gate `terrain` (`crictl stats`, working set), briques de confiance levées et
royaume importé, sondes retirées :

| Conteneur | Working set |
|---|---|
| `confiance/keycloak` | 633 Mio |
| `confiance/keycloak-operator` | 227 Mio |
| `confiance/keycloak-pg` (postgres, CNPG) | 114 Mio |
| `flux-system/kustomize-controller` | 106 Mio |
| `flux-system/source-controller` | 64 Mio |
| `confiance/openbao` | 47 Mio |
| `kube-system/coredns` | 46 Mio |
| `flux-system/helm-controller` | 36 Mio |
| `cnpg-system/cnpg` (opérateur) | 33 Mio |
| `kube-system/local-path-provisioner` | 30 Mio |
| **Total des conteneurs** | **1 339 Mio** |

| Mesure | Valeur |
|---|---|
| Conteneur `k3d-kongruenz-terrain-server-0` (`docker stats`, cache de pages compris) | 2,86 Gio |
| Poste pendant le test (`free -m`) | utilisée 2 946 Mo, disponible 4 902 Mo |

A-6, option 1 (opérateur) **tient** : Keycloak et son opérateur pèsent ≈ 860 Mio, sous le plafond de
la famille `confiance` (2 560 Mio de limites). L'opérateur coûte à lui seul ≈ 230 Mio de plus que le
chart (option 2), écart accepté. L'import du royaume est un Job ponctuel (limite 512 Mio, ≈ 6 min à
la limite de CPU de 1) : non compté ci-dessus, il est terminé au moment de la mesure. Reste pour la
tranche : CNPG de l'OS et Garage (mesurés en 4.4, ci-dessous), l'OS (4.5) `[à confirmer]`.

Même passage rejoué sur `rancher/k3s:v1.35.11-k3s1` (par empreinte, 2026-12-12) : gate `terrain`
vert de bout en bout, mêmes adresses (API 172.28.0.4, poste 172.28.0.1), total des conteneurs
1 372 Mio.

## 2026-12-12 — story 4.4 : Garage et base de l'OS en plus (k3s v1.35.11)

Fin du gate `terrain`, toutes les briques de la tranche hors OS levées (working set, `crictl stats`) :

| Conteneur | Working set |
|---|---|
| `confiance/keycloak` | 584 Mio |
| `confiance/keycloak-operator` | 225 Mio |
| `confiance/keycloak-pg` (postgres) | 106 Mio |
| `flux-system/kustomize-controller` | 96 Mio |
| `flux-system/source-controller` | 74 Mio |
| `donnees/os-pg` (postgres, base de l'OS) | 54 Mio |
| `flux-system/helm-controller` | 51 Mio |
| `confiance/openbao` | 49 Mio |
| `kube-system/coredns` | 45 Mio |
| `cnpg-system/cnpg` (opérateur) | 28 Mio |
| `kube-system/local-path-provisioner` | 28 Mio |
| `donnees/garage` | 15 Mio |
| **Total des conteneurs** | **1 356 Mio** |

Garage (15 Mio) et la base de l'OS (54 Mio) ajoutent moins de 100 Mio ; le total reste dans le bruit
de mesure du passage 4.3 (Keycloak varie de ≈ 50 Mio d'un passage à l'autre). Le terrain complet
hors OS tient donc sur le poste de 7 Go, contrairement à l'hypothèse de l'architecture § 5
(« terrain réduit, sans Keycloak ou sans Garage ») ; l'OS (4.5) reste à mesurer `[à confirmer]`.

## 2026-12-12 — images montées pour le plancher Trivy (k3s v1.37.3, Flux v2.10.2)

Même terrain complet, gate vert de bout en bout (mêmes adresses : API 172.28.0.4, poste 172.28.0.1 ;
12 flux déclarés passent, 356 refusés). Total des conteneurs : 1 573 Mio (Keycloak 641, son opérateur
278, kustomize-controller 114, keycloak-pg 100, helm-controller 83, opérateur CNPG 78,
source-controller 75, OpenBao 56, os-pg 55, coredns 51, local-path 34, Garage 7). Hausse de ≈ 220 Mio
sur le passage précédent, surtout l'opérateur Keycloak (+53) et l'opérateur CNPG (+50) ; écart entre
passages ou effet de k3s 1.37, non départagé.

## 2026-12-12 — story 4.5 : l'OS d'associé en plus (k3s v1.37.3, sous-réseau 172.27)

Fin du gate `terrain`, terrain complet et OS d'associé déployé par Flux à son empreinte (working set,
`crictl stats`) : total des conteneurs **1 522 Mio** (Keycloak 660, son opérateur 251, keycloak-pg
118, kustomize-controller 116, source-controller 72, helm-controller 67, os-pg 57, OpenBao 53,
opérateur CNPG 43, coredns 43, local-path 30, Garage 10, **OS d'associé 1 Mio**). Conteneur du nœud
k3s : 3,0 Gio (`docker stats`, cache compris) ; poste : 4,7 Go disponibles sur 7,8 pendant la mesure.

L'OS ne pèse presque rien parce qu'il ne fait presque rien : il branche des ports absents
(`docs/pilotage/attente-4.5.md`, E-1) ; la mesure est à refaire quand il lira sa base, OpenBao et les
clés de Keycloak.

**Latence** (mesure, pas gate ; curl séquentiel depuis le poste, NodePort → kube-proxy → pod, 300
requêtes chacune) : `GET /sante` médiane 1,2 ms, p95 1,8 ms ; `POST /v1/commandes` sans jeton (401)
médiane 1,1 ms, p95 1,4 ms ; avec un jeton d'agent de Keycloak (refusé) médiane 1,1 ms, p95 1,4 ms.
Aucune de ces requêtes ne touche la base ni OpenBao : ce n'est pas la latence d'une commande acceptée.

Second passage le même jour, gate `terrain` **à côté de la livraison** `kongruenz-livre` levée
(sous-réseau 172.16, E-3) : vert ; conteneurs 1 465 Mio, OS 1 Mio ; poste descendu vers 2,2 Go
disponibles au pic (Keycloak). Latence plus dispersée sous cette charge : `GET /sante` p95 3,9 ms,
commandes refusées p95 2,3 ms (médianes 1,4 ms).
