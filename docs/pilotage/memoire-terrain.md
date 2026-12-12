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
