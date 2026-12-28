# shellcheck shell=bash
# Levée du terrain poste-k3d × dev (sourcé, jamais exécuté seul), commune au gate `terrain`
# (harness/run-terrain.sh : levée, preuves, destruction) et à la livraison locale
# (harness/livrer-local.sh : levée, smoke, grappe gardée). Un seul chemin, depuis Git : l'artefact
# OCI est le dossier deploiement/ de l'arbre, plus les secrets d'amorçage chiffrés par SOPS et
# l'empreinte de l'image de l'OS construite depuis les fichiers suivis.
#
# L'appelant définit : KZ_RACINE (commun.sh), D (deploiement/), P (plomberie/), FLUX (flux.yaml),
# T (dossier temporaire), L (dossier d'état local, ignoré par git : clés age de test, parts
# d'OpenBao), KUBECONFIG, et une fonction `echec <message>` qui sort en rouge. versions.env sourcé.
# Paramètres d'instance (défauts : ceux du gate) :
#   KZ_GRAPPE          nom de la grappe k3d                         (kongruenz-terrain)
#   KZ_REGISTRE        nom du registre local k3d                     (kongruenz-registre)
#   KZ_REGISTRE_PORT   port du registre sur 127.0.0.1                (5111)
#   KZ_PORTS_HOTE      ports de l'hôte liés aux NodePort 30080-30082 (« 30080 30081 30082 »)
#   KZ_SOUS_RESEAU     préfixe /16 du réseau Docker de la grappe (« 172.28 » ; sinon le premier libre
#                      de KZ_SOUS_RESEAUX, choisi par instance_deploiement)
# Le dépôt déclare l'API et l'origine « poste » dans 172.28.0.0/16 (plomberie/flux.yaml, k3d.yaml) ;
# quand ce réseau est pris sur le poste (constaté le 2026-12-12 : un autre projet le tient), l'instance
# est rendue sur une copie de deploiement/ où seul ce préfixe change (attente-4.5, E-3) : mêmes
# adresses dans le réseau (.1 passerelle, .4 serveur), mêmes politiques, mêmes preuves.
KZ_GRAPPE="${KZ_GRAPPE:-kongruenz-terrain}"
KZ_REGISTRE="${KZ_REGISTRE:-kongruenz-registre}"
KZ_REGISTRE_PORT="${KZ_REGISTRE_PORT:-5111}"
KZ_PORTS_HOTE="${KZ_PORTS_HOTE:-30080 30081 30082}"
KZ_NODEPORTS="30080 30081 30082"

KZ_SOUS_RESEAUX="${KZ_SOUS_RESEAUX:-172.28 172.27 172.16 10.228 10.229}"

etape() { echo ""; echo "▶ $*"; }

# sous_reseaux_pris : les préfixes /16 des réseaux Docker du poste.
sous_reseaux_pris() {
  docker network ls -q | xargs -r docker network inspect --format '{{range .IPAM.Config}}{{.Subnet}} {{end}}' \
    | tr ' ' '\n' | sed -n -E 's#^([0-9]+\.[0-9]+)\.[0-9]+\.[0-9]+/[0-9]+$#\1#p' | sort -u
}

# instance_deploiement : choisit le sous-réseau de l'instance (KZ_SOUS_RESEAU imposé, sinon le premier
# libre) et, s'il n'est pas celui du dépôt, rend D, P et FLUX sur une copie où seul le préfixe change.
# À appeler avant toute lecture de $D, avec T défini ; le dépôt n'est jamais réécrit.
instance_deploiement() {
  local pris c
  pris="$(sous_reseaux_pris)"
  if [ -z "${KZ_SOUS_RESEAU:-}" ]; then
    for c in $KZ_SOUS_RESEAUX; do grep -qx "$c" <<<"$pris" || { KZ_SOUS_RESEAU="$c"; break; }; done
    [ -n "${KZ_SOUS_RESEAU:-}" ] || echec "aucun sous-réseau libre parmi : $KZ_SOUS_RESEAUX"
  fi
  echo "  sous-réseau de l'instance : $KZ_SOUS_RESEAU.0.0/16 (déclaré au dépôt : 172.28.0.0/16)"
  [ "$KZ_SOUS_RESEAU" = 172.28 ] && return 0
  rm -rf "$T/deploiement"; mkdir -p "$T/deploiement"
  tar -C "$D" --exclude=./poste-k3d/local -cf - . | tar -C "$T/deploiement" -xf -
  grep -rlF '172.28.0.' "$T/deploiement/plomberie" "$T/deploiement/poste-k3d/k3d.yaml" "$T/deploiement/applicatif/briques/zone-1/os-pg.yaml" \
    | xargs -r sed -i "s/172\.28\.0\./$KZ_SOUS_RESEAU.0./g"
  D="$T/deploiement"; P="$D/plomberie"; FLUX="$P/flux.yaml"
}

# port_hote <NodePort> : le port de l'hôte qui y mène.
port_hote() {
  local i=0 n p; read -ra p <<<"$KZ_PORTS_HOTE"
  for n in $KZ_NODEPORTS; do [ "$n" = "$1" ] && { echo "${p[$i]}"; return; }; i=$((i + 1)); done
  return 1
}

ressources() {  # contrôle avant tout tirage d'images (règle du poste : 20 Go libres sur /mnt/z)
  local dispo libre; dispo=$(free -m | awk '/^Mem:/ {print $7}')
  libre=$(df -BG --output=avail /mnt/z 2>/dev/null | tail -1 | tr -dc 0-9); libre=${libre:-0}
  echo "  mémoire disponible ${dispo} Mo ; /mnt/z libre ${libre} Go"
  [ "$dispo" -ge 2500 ] || echec "moins de 2,5 Go de mémoire disponible"
  [ "$libre" -ge 20 ] || echec "moins de 20 Go libres sur /mnt/z : aucun tirage d'images"
}

# Configuration k3d de l'instance : celle du dépôt, nom, ports de l'hôte et registre remplacés.
k3d_config() {
  python3 - "$D/poste-k3d/k3d.yaml" "$KZ_GRAPPE" "$KZ_REGISTRE" "$KZ_REGISTRE_PORT" "$KZ_PORTS_HOTE" <<'PY'
import sys, yaml
src, grappe, registre, port, hotes = sys.argv[1:6]
c = yaml.safe_load(open(src))
c["metadata"]["name"] = grappe
hotes = hotes.split()
for i, p in enumerate(c["ports"]):
    _, _, noeud = p["port"].rpartition(":")
    p["port"] = f"127.0.0.1:{hotes[i]}:{noeud}"
c["registries"]["use"] = [f"k3d-{registre}:{port}"]
yaml.safe_dump(c, sys.stdout, sort_keys=False)
PY
}

ports_libres() {
  local p
  for p in $KZ_PORTS_HOTE "$KZ_REGISTRE_PORT"; do
    ss -ltnH "sport = :$p" | grep -q . && echec "port $p de l'hôte déjà pris"
  done
  return 0
}

grappe_existe() {
  k3d cluster list -o json | python3 -c 'import json,sys; sys.exit(0 if any(c["name"]==sys.argv[1] for c in json.load(sys.stdin)) else 1)' "$1"
}

# lever_grappe : registre, grappe, nœud et coredns prêts, API à l'adresse déclarée.
lever_grappe() {
  etape "grappe k3d $KZ_GRAPPE ($K3S_IMAGE)"
  ressources
  # Un réseau resté d'une session (vide, à notre nom) garderait son ancien sous-réseau.
  if docker network inspect "k3d-$KZ_GRAPPE" >/dev/null 2>&1; then
    [ "$(docker network inspect "k3d-$KZ_GRAPPE" --format '{{len .Containers}}')" = 0 ] || echec "réseau k3d-$KZ_GRAPPE occupé"
    docker network rm "k3d-$KZ_GRAPPE" >/dev/null || echec "réseau k3d-$KZ_GRAPPE resté d'une session"
  fi
  k3d_config >"$T/k3d.yaml" || echec "configuration k3d"
  k3d registry create "$KZ_REGISTRE" --port "127.0.0.1:$KZ_REGISTRE_PORT" >"$T/k3d.log" 2>&1 || { cat "$T/k3d.log"; echec "registre"; }
  timeout 300 k3d cluster create --config "$T/k3d.yaml" --image "$K3S_IMAGE" --wait --timeout 240s >>"$T/k3d.log" 2>&1 \
    || { tail -20 "$T/k3d.log"; echec "création de la grappe"; }
  k3d kubeconfig get "$KZ_GRAPPE" >"$KUBECONFIG"
  attendre_noeud
  verifier_api
}

attendre_noeud() {
  kubectl wait --for=condition=Ready node --all --timeout=180s >/dev/null || echec "nœud non prêt"
  timeout 180 bash -c 'until kubectl -n kube-system get deploy coredns >/dev/null 2>&1; do sleep 3; done' || echec "coredns absent"
  kubectl -n kube-system rollout status deploy/coredns --timeout=180s >/dev/null || echec "coredns non prêt"
}

# L'API vue par une politique est l'adresse du nœud serveur (après traduction) : elle doit être la
# cible déclarée dans flux.yaml, sinon les ouvertures vers l'API viseraient une autre machine.
verifier_api() {
  kubectl version -o json | python3 -c 'import json,sys; print("  serveur", json.load(sys.stdin)["serverVersion"]["gitVersion"])'
  local api_vue api_decl
  api_vue="$(kubectl get endpointslice -n default -l kubernetes.io/service-name=kubernetes -o jsonpath='{.items[0].endpoints[0].addresses[0]}')"
  api_decl="$(python3 -c 'import yaml,sys; print(yaml.safe_load(open(sys.argv[1]))["cibles"]["api"]["cidr"])' "$FLUX")"
  echo "  API de la grappe : $api_vue ; déclarée : $api_decl"
  # Instance rendue sur une copie (sous-réseau autre que celui du dépôt, E-3) : k3d ne garantit pas
  # l'ordre des adresses (constaté : serveur en .3 une fois, .4 l'autre). L'adresse observée, prise
  # dans le sous-réseau de l'instance, remplace celle de la copie, avant toute politique appliquée.
  if [ "$api_vue/32" != "$api_decl" ] && [ "$D" = "$T/deploiement" ] && [[ "$api_vue" == "$KZ_SOUS_RESEAU".0.* ]]; then
    grep -rlF "$api_decl" "$P" | xargs -r sed -i "s#${api_decl//./\\.}#$api_vue/32#g"
    api_decl="$(python3 -c 'import yaml,sys; print(yaml.safe_load(open(sys.argv[1]))["cibles"]["api"]["cidr"])' "$FLUX")"
    echo "  instance rendue : API de la copie posée à $api_decl (adresse observée)"
  fi
  [ "$api_vue/32" = "$api_decl" ] || echec "l'API de la grappe ($api_vue) n'est pas la cible déclarée ($api_decl)"
}

installer_flux() {
  etape "Flux ($FLUX_VERSION : $FLUX_COMPOSANTS)"
  [ "$(flux version --client 2>/dev/null | awk '{print $2}')" = "$FLUX_VERSION" ] || echec "CLI flux ≠ $FLUX_VERSION (versions.env)"
  # Manifestes du CLI, images remplacées par leur empreinte (versions.env) : chaque étiquette de
  # l'export doit avoir sa ligne, sinon le CLI et FLUX_IMAGES divergent.
  timeout 120 flux install --export --components "$FLUX_COMPOSANTS" --network-policy=false >"$T/flux-manifestes.yaml" 2>"$T/flux.log" \
    || { tail -5 "$T/flux.log"; echec "export des manifestes de Flux"; }
  local ref
  for ref in $FLUX_IMAGES; do
    grep -q "image: ${ref%@*}$" "$T/flux-manifestes.yaml" || echec "l'export de Flux ne nomme pas ${ref%@*} (versions.env)"
    sed -i "s|image: ${ref%@*}$|image: $ref|" "$T/flux-manifestes.yaml"
  done
  grep -E '^\s*image: ' "$T/flux-manifestes.yaml" | grep -v '@sha256:' && echec "image de Flux sans empreinte"
  timeout 300 kubectl apply --server-side -f "$T/flux-manifestes.yaml" >>"$T/flux.log" 2>&1 || { tail -5 "$T/flux.log"; echec "installation de Flux"; }
  timeout 300 kubectl -n flux-system rollout status deploy --timeout=280s >>"$T/flux.log" 2>&1 || { tail -5 "$T/flux.log"; echec "Flux non prêt"; }
}

# cles_age : une clé de TEST par zone (Sluis ADR-043 § 5), locale, ignorée par git, donnée à Flux.
cles_age() {
  mkdir -p "$L"; chmod 700 "$L"
  local z c
  for z in 1 2; do
    c="$L/cle-age-test-zone-$z.txt"
    [ -f "$c" ] || { age-keygen -o "$c" 2>/dev/null && echo "  clé de test de la zone $z créée (locale, ignorée par git)"; }
    chmod 600 "$c"
    kubectl -n flux-system create secret generic "sops-age-zone-$z" --from-file=age.agekey="$c" --dry-run=client -o yaml \
      | kubectl apply -f - >/dev/null || echec "secret de déchiffrement de Flux (zone $z)"
  done
}

# secrets_chiffres <dossier> : tire les secrets d'amorçage, les chiffre par SOPS vers la clé de
# leur zone dans <dossier>/zone-N/, prouve qu'aucun clair n'y reste et que la clé de la zone 1 ne
# déchiffre pas la zone 2. Empreintes des valeurs dans $T/empreintes.txt.
secrets_chiffres() {
  local dest="$1" CLAIR="$T/clair" zd z pub f
  ( umask 077; python3 "$D/poste-k3d/secrets-dev.py" "$CLAIR" "$T/empreintes.txt" ) || echec "génération des secrets"
  for zd in "$CLAIR"/zone-*; do
    z="${zd##*/}"; pub="$(age-keygen -y "$L/cle-age-test-$z.txt")"; mkdir -p "$dest/$z"
    # Configuration SOPS explicite : celle du dépôt (.sops.yaml du gabarit initial) ne vaut pas ici.
    printf 'creation_rules:\n  - age: %s\n    encrypted_regex: "^(data|stringData)$"\n' "$pub" >"$T/sops-$z.yaml"
    for f in "$zd"/*.yaml; do
      sops --config "$T/sops-$z.yaml" --encrypt "$f" >"$dest/$z/$(basename "$f" .yaml).sops.yaml" \
        || echec "chiffrement SOPS de $(basename "$f")"
    done
  done
  # Aucun clair : chaque valeur tirée est cherchée telle quelle, elle doit être absente.
  python3 - "$CLAIR" "$dest" <<'PY' || echec "une valeur de secret en clair dans l'artefact"
import os, sys, yaml
clair, art = sys.argv[1], sys.argv[2]
vals = [v for r, _, fs in os.walk(clair) for f in fs for v in yaml.safe_load(open(os.path.join(r, f)))["stringData"].values() if len(v) > 16]
for racine, _, fichiers in os.walk(art):
    for n in fichiers:
        texte = open(os.path.join(racine, n), "rb").read()
        if any(v.encode() in texte for v in vals):
            sys.exit(f"clair trouvé dans {n}")
print(f"  {len(vals)} valeurs tirées, aucune en clair dans les secrets chiffrés")
PY
  rm -rf "$CLAIR"
  grep -L '^sops:' "$dest"/zone-*/*.sops.yaml | grep -q . && echec "un secret sans métadonnées SOPS"
  # La clé de la zone 1 ne déchiffre pas les secrets de la zone 2 (destinataires distincts).
  if SOPS_AGE_KEY_FILE="$L/cle-age-test-zone-1.txt" sops --config "$T/sops-zone-2.yaml" --decrypt "$(ls "$dest"/zone-2/*.sops.yaml | head -1)" >/dev/null 2>&1; then
    echec "la clé de la zone 1 déchiffre un secret de la zone 2"
  fi
  echo "  la clé de la zone 1 ne déchiffre pas la zone 2"
}

CACHE="$HOME/.cache/kongruenz-terrain/charts"
# pousser_chart <dépôt> <nom> <version> <sha256> : chart officiel, empreinte vérifiée, au registre.
pousser_chart() {
  mkdir -p "$CACHE"
  local tgz="$CACHE/$2-$3.tgz"
  [ -f "$tgz" ] || timeout 120 helm pull "$2" --repo "$1" --version "$3" -d "$CACHE" >/dev/null 2>&1 || echec "tirage du chart $2 $3"
  [ "$(sha256sum "$tgz" | cut -d' ' -f1)" = "$4" ] || echec "empreinte du chart $2 $3 différente de versions.env"
  timeout 120 helm push "$tgz" "oci://127.0.0.1:$KZ_REGISTRE_PORT/charts" --plain-http >/dev/null 2>&1 || echec "poussée du chart $2"
  echo "  $2 $3 : empreinte conforme, poussé"
}

pousser_charts() {
  pousser_chart https://openbao.github.io/openbao-helm openbao "$OPENBAO_CHART_VERSION" "$OPENBAO_CHART_SHA256"
  pousser_chart https://cloudnative-pg.github.io/charts cloudnative-pg "$CNPG_CHART_VERSION" "$CNPG_CHART_SHA256"
  # Garage ne publie pas de dépôt Helm : le chart officiel est pris dans l'archive des sources de
  # l'étiquette, après vérification de son empreinte, puis empaqueté et poussé.
  mkdir -p "$CACHE"
  local tar_garage="$CACHE/garage-$GARAGE_VERSION.tar.gz"
  [ -f "$tar_garage" ] || timeout 300 curl -sfL -o "$tar_garage" "$GARAGE_SOURCES_URL" || echec "tirage des sources de Garage"
  [ "$(sha256sum "$tar_garage" | cut -d' ' -f1)" = "$GARAGE_SOURCES_SHA256" ] || echec "empreinte des sources de Garage différente de versions.env"
  mkdir -p "$T/garage-sources"
  tar -xzf "$tar_garage" -C "$T/garage-sources" garage/script/helm/garage || echec "extraction du chart de Garage"
  grep -qx "version: $GARAGE_CHART_VERSION" "$T/garage-sources/garage/script/helm/garage/Chart.yaml" || echec "version du chart de Garage ≠ $GARAGE_CHART_VERSION"
  helm package "$T/garage-sources/garage/script/helm/garage" -d "$T" >/dev/null || echec "empaquetage du chart de Garage"
  timeout 120 helm push "$T/garage-$GARAGE_CHART_VERSION.tgz" "oci://127.0.0.1:$KZ_REGISTRE_PORT/charts" --plain-http >/dev/null 2>&1 || echec "poussée du chart garage"
  echo "  garage $GARAGE_CHART_VERSION : sources $GARAGE_VERSION d'empreinte conforme, empaqueté, poussé"
  # La pile de la tranche (story 4.5), depuis le dépôt : dépendances locales, empaquetée, poussée.
  rm -rf "$T/pile" && mkdir -p "$T/pile" && cp -r "$D/applicatif" "$T/pile/"
  helm dependency build "$T/pile/applicatif/os-associe" >/dev/null 2>&1 && helm dependency build "$T/pile/applicatif/piles/tranche" >/dev/null 2>&1 \
    || echec "dépendances de la pile de la tranche"
  helm package "$T/pile/applicatif/piles/tranche" -d "$T/pile" >/dev/null || echec "empaquetage de la pile de la tranche"
  timeout 120 helm push "$T/pile"/pile-tranche-*.tgz "oci://127.0.0.1:$KZ_REGISTRE_PORT/charts" --plain-http >/dev/null 2>&1 || echec "poussée de la pile"
  echo "  pile-tranche : empaquetée depuis le dépôt, poussée"
}

# pousser_image_os : construit l'image de l'OS (fichiers suivis, harness/image-os.sh), la pousse au
# registre local et écrit son dépôt, son étiquette et son EMPREINTE dans $T/image-os.yaml. Le
# verrou commun est déjà tenu par l'appelant : image-os.sh est appelé directement.
pousser_image_os() {
  etape "image de l'OS : construite depuis les fichiers suivis, poussée au registre local"
  local etiq loc id ref emp
  etiq="$(git -C "$KZ_RACINE" rev-parse --short=12 HEAD 2>/dev/null || echo local)"
  [ -z "$(git -C "$KZ_RACINE" status --porcelain -- Cargo.toml Cargo.lock crates modules apps Containerfile 2>/dev/null)" ] || etiq="$etiq-modifie"
  loc="127.0.0.1:$KZ_REGISTRE_PORT/kongruenz/os-associe:$etiq"
  id="$(KZ_IMAGE_JOURNAL="$T/image-os.log" bash "$KZ_RACINE/harness/image-os.sh" "$loc" | tail -1)" \
    || { tail -20 "$T/image-os.log"; echec "construction de l'image de l'OS"; }
  timeout 300 docker push --quiet "$loc" >"$T/push-image.log" 2>&1 || { cat "$T/push-image.log"; echec "poussée de l'image de l'OS"; }
  ref="$(docker image inspect "$loc" --format '{{range .RepoDigests}}{{println .}}{{end}}' | grep "^127.0.0.1:$KZ_REGISTRE_PORT/" | head -1)"
  emp="${ref#*@}"
  [[ "$emp" == sha256:* ]] || echec "empreinte de l'image poussée introuvable"
  # Nom vu par containerd : le miroir écrit par k3d dans registries.yaml du nœud.
  printf 'os-associe:\n  image:\n    depot: k3d-%s:%s/kongruenz/os-associe\n    etiquette: "%s"\n    empreinte: "%s"\n' \
    "$KZ_REGISTRE" "$KZ_REGISTRE_PORT" "$etiq" "$emp" >"$T/image-os.yaml"
  IMAGE_OS_EMPREINTE="$emp"
  echo "  image $id ; poussée : $etiq@$emp"
}

# pousser_artefact <dossier des secrets chiffrés> : artefact OCI = deploiement/ de l'arbre, secrets
# chiffrés, empreinte de l'image de l'OS ; aucune clé locale, aucun clair.
pousser_artefact() {
  etape "artefact OCI au registre local"
  local ART="$T/artefact" rev
  rm -rf "$ART"; mkdir -p "$ART/secrets/dev"
  tar -C "$D" --exclude=./poste-k3d/local --exclude='*.tgz' --exclude=Chart.lock -cf - . | tar -C "$ART" -xf -
  cp -r "$1"/zone-* "$ART/secrets/dev/"
  cp "$T/image-os.yaml" "$ART/applicatif/os/poste-k3d-dev/image.yaml"
  # Génération de la base et, pour une base restaurée, son amorce (story 4.6, harness/sauvegardes.sh).
  declare -F sauvegardes_rendre_os_pg >/dev/null || echec "harness/sauvegardes.sh non chargé : génération de la base inconnue"
  sauvegardes_rendre_os_pg "$ART/applicatif/briques/zone-1/os-pg.yaml" || echec "rendu de os-pg"
  # L'émetteur attendu des jetons suit le port de l'hôte où le poste appelle Keycloak (story 4.5b).
  sed -i "s|http://127.0.0.1:30080/|http://127.0.0.1:$(port_hote 30080)/|" "$ART/applicatif/os/poste-k3d-dev/instance.yaml"
  grep -rl 'PRIVATE KEY\|AGE-SECRET-KEY' "$ART" | grep -q . && echec "une clé privée dans l'artefact"
  rev="$(git -C "$KZ_RACINE" branch --show-current 2>/dev/null || echo local)@sha1:$(git -C "$KZ_RACINE" rev-parse HEAD 2>/dev/null || echo 0000000000000000000000000000000000000000)"
  # Même règle que livrer-applications.sh : un deploiement/ non propre n'est pas le commit (L4b-5).
  [ -z "$(git -C "$KZ_RACINE" status --porcelain -- deploiement 2>/dev/null)" ] || rev="$rev-modifie"
  publier_artefact "oci://127.0.0.1:$KZ_REGISTRE_PORT/kongruenz/deploiement" "$ART" "$KZ_GRAPPE" "$rev" \
    >"$T/push.log" 2>&1 || { cat "$T/push.log"; echec "poussée de l'artefact"; }
  echo "  artefact poussé ($rev), étiquette du commit : $(etiquette_commit "$rev" || echo aucune)"
}

# amorcer_flux : sources et Kustomizations de l'instance ; le registre de l'instance remplace celui
# du dépôt (k3d-kongruenz-registre:5000) dans les sources.
amorcer_flux() {
  kustomize build "$D/poste-k3d/flux-dev" | sed "s|k3d-kongruenz-registre:5000|k3d-$KZ_REGISTRE:5000|g" \
    | kubectl apply -f - >/dev/null || echec "amorce Flux"
}

# dns_poste : chaque domaine de recherche hérité du poste (resolv.conf du nœud k3d, ex. le domaine
# de Tailscale) reçoit de CoreDNS une réponse « nom inconnu » immédiate. Sans elle, une question pour
# ce domaine reste sans réponse ; le résolveur musl des images statiques s'arrête alors au lieu de
# passer au nom absolu, et l'OS ne joint plus ni OpenBao, ni sa base, ni Keycloak (attente-4.5 E-14).
# Rejouable ; aucun domaine du poste n'a à être joint depuis la grappe (Internet refusé).
dns_poste() {
  local domaines d conf=""
  domaines="$(docker exec "k3d-$KZ_GRAPPE-server-0" sh -c 'sed -n "s/^search //p" /etc/resolv.conf' 2>/dev/null)"
  for d in $domaines; do
    case "$d" in *cluster.local) continue ;; esac
    [[ "$d" =~ ^[A-Za-z0-9.-]+$ ]] || echec "domaine de recherche du poste hors forme"
    conf+="$d:53 {"$'\n'"    errors"$'\n'"    template ANY ANY {"$'\n'"        rcode NXDOMAIN"$'\n'"    }"$'\n'"}"$'\n'
  done
  [ -n "$conf" ] || { echo "  DNS : aucun domaine de recherche hérité du poste"; return 0; }
  kubectl -n kube-system create configmap coredns-custom --from-literal=poste.server="$conf" --dry-run=client -o yaml \
    | kubectl apply -f - >/dev/null || echec "domaines du poste dans CoreDNS"
  kubectl -n kube-system rollout restart deployment/coredns >/dev/null \
    && kubectl -n kube-system rollout status deployment/coredns --timeout=180s >/dev/null || echec "CoreDNS redémarré"
  echo "  DNS : domaines du poste refusés tout de suite ($(echo $domaines | tr -s ' ' ','))"
}

attendre_ks() {  # <délai> <kustomization…>
  local delai=$1; shift
  kubectl -n flux-system wait kustomization "$@" --for=condition=Ready --timeout="$delai" >/dev/null \
    || { kubectl -n flux-system get kustomization,helmrelease -A; echec "Kustomization non prête : $*"; }
}

# bao_racine <commande bao…> : jeton racine de test lu dans les parts chiffrées, passé par l'entrée
# standard (jamais en argument ni à l'écran).
bao_racine() {
  age -d -i "$L/cle-age-test-zone-2.txt" "$L/parts-openbao.age" | python3 -c 'import json,sys; print(json.load(sys.stdin)["root_token"])' \
    | kubectl -n confiance exec -i openbao-0 -- sh -c "read -r BAO_TOKEN; export BAO_TOKEN; $*"
}

attendre_openbao_scelle() {  # OpenBao démarré, qui répond (scellé ou non)
  timeout 900 bash -c 'until kubectl -n confiance get pod openbao-0 >/dev/null 2>&1; do sleep 5; done' || echec "pod openbao-0 absent"
  kubectl -n confiance wait --for=jsonpath='{.status.phase}'=Running pod/openbao-0 --timeout=600s >/dev/null || echec "OpenBao ne démarre pas"
  timeout 120 bash -c 'until kubectl -n confiance exec openbao-0 -- bao status >/dev/null 2>&1; [ $? -ne 1 ]; do sleep 3; done' \
    || echec "OpenBao ne répond pas"
}

# openbao_pret : initialise au premier démarrage, descelle, puis transit et clé ed25519 non
# exportable s'ils manquent. Rejouable : rien n'est réinitialisé ni réécrit.
openbao_pret() {
  attendre_openbao_scelle
  # `bao status` sort en 2 quand OpenBao est scellé : lu dans une variable, pas dans un tube (pipefail).
  local etat_bao
  etat_bao="$(kubectl -n confiance exec openbao-0 -- bao status -format=json 2>/dev/null || true)"
  printf '%s' "$etat_bao" | grep -q '"initialized"' || echec "état d'OpenBao illisible"
  if printf '%s' "$etat_bao" | grep -q '"initialized": false'; then
    rm -f "$L/parts-openbao.age"
    KZ_LOCAL="$L" bash "$KZ_RACINE/harness/deverrouiller-openbao.sh" --initialiser || echec "initialisation ou descellement"
  else
    KZ_LOCAL="$L" bash "$KZ_RACINE/harness/deverrouiller-openbao.sh" || echec "descellement"
  fi
  bao_racine "bao secrets list -format=json" | grep -q '"transit/"' \
    || bao_racine "bao secrets enable transit" >/dev/null || echec "moteur transit"
  bao_racine "bao read transit/keys/signature-audit" >/dev/null 2>&1 \
    || bao_racine "bao write -f transit/keys/signature-audit type=ed25519 exportable=false" >/dev/null || echec "clé de transit"
}

# bao_racine_avec <commande bao…> : comme bao_racine ; la suite de l'entrée standard (après le
# jeton racine) va à la commande. Une valeur secrète passe ainsi par l'entrée, jamais en argument.
bao_racine_avec() {
  { age -d -i "$L/cle-age-test-zone-2.txt" "$L/parts-openbao.age" | python3 -c 'import json,sys; print(json.load(sys.stdin)["root_token"])'; cat; } \
    | kubectl -n confiance exec -i openbao-0 -- sh -c "read -r BAO_TOKEN; export BAO_TOKEN; $*"
}

# openbao_jeton_os : politique `os-signature` (signer avec `signature-audit`, lire sa description) et
# jeton de l'OS sous l'identifiant tiré dans le secret `os-associe-openbao` (story 4.5b, attente-4.5
# E-10). Rejouable : un jeton vivant n'est pas recréé ; un jeton échu (768 h) l'est.
openbao_jeton_os() {
  printf '%s\n' 'path "transit/sign/signature-audit" { capabilities = ["update"] }' \
    'path "transit/keys/signature-audit" { capabilities = ["read"] }' \
    | bao_racine_avec "bao policy write os-signature - >/dev/null" || echec "politique os-signature"
  timeout 300 bash -c 'until kubectl -n os get secret os-associe-openbao >/dev/null 2>&1; do sleep 5; done' \
    || echec "secret os-associe-openbao absent (Flux, secrets-zone-1)"
  sec os os-associe-openbao jeton | bao_racine_avec \
    'read -r ID; printf "%s" "$ID" | bao write auth/token/lookup token=- >/dev/null 2>&1 || printf "%s" "$ID" | bao write auth/token/create-orphan id=- policies=os-signature ttl=768h no_default_policy=true >/dev/null' \
    || echec "jeton OpenBao de l'OS"
  echo "  politique os-signature et jeton de l'OS présents (valeur jamais affichée)"
}

# os_base_migrer : rôle applicatif `kongruenz_app` (géré par CNPG) présent, puis migrations du
# schéma PROPOSÉ (A-9) jouées par le propriétaire `kongruenz`, chacune une fois (attente-4.5 E-7).
os_base_migrer() {
  local primaire m
  primaire="$(kubectl -n donnees get pod -l cnpg.io/cluster=os-pg,cnpg.io/instanceRole=primary -o jsonpath='{.items[0].metadata.name}')"
  [ -n "$primaire" ] || echec "primaire de os-pg introuvable"
  psql_os() { kubectl -n donnees exec -i "$primaire" -c postgres -- psql -U postgres -d kongruenz -v ON_ERROR_STOP=1 -qtA "$@"; }
  timeout 300 bash -c 'until kubectl -n donnees exec "$1" -c postgres -- psql -U postgres -d kongruenz -tAc "SELECT 1 FROM pg_roles WHERE rolname = '"'"'kongruenz_app'"'"'" 2>/dev/null | grep -q 1; do sleep 5; done' _ "$primaire" \
    || echec "rôle kongruenz_app absent de os-pg (rôle géré par CNPG)"
  if [ "$(psql_os -c "SELECT to_regclass('public.audit_entrees') IS NULL")" = t ]; then
    m="$KZ_RACINE/crates/kongruenz-postgres/migrations/0001_audit.up.sql"
    { echo "SET ROLE kongruenz;"; cat "$m"; } | psql_os >/dev/null || echec "migration 0001"
    echo "  migration 0001 appliquée"
  fi
  if [ "$(psql_os -c "SELECT count(*) FROM information_schema.columns WHERE table_name = 'audit_entrees' AND column_name = 'sequence'")" = 0 ]; then
    m="$KZ_RACINE/crates/kongruenz-postgres/migrations/0002_sequence.up.sql"
    { echo "SET ROLE kongruenz;"; cat "$m"; } | psql_os >/dev/null || echec "migration 0002"
    echo "  migration 0002 appliquée"
  fi
  # CNPG ne laisse pas PUBLIC se connecter (ACL de la base : `=T/kongruenz`), à la différence du
  # PostgreSQL éphémère du gate `services` : le rôle applicatif reçoit CONNECT, du propriétaire,
  # à chaque passage (idempotent ; attente-4.5 E-13).
  echo "SET ROLE kongruenz; GRANT CONNECT ON DATABASE kongruenz TO kongruenz_app;" | psql_os >/dev/null \
    || echec "droit de connexion du rôle applicatif"
  echo "  base de l'OS : rôle applicatif présent et autorisé à se connecter, migrations 0001 et 0002 en place"
}

attendre_keycloak() {
  attendre_ks 1500s briques-zone-2
  kubectl -n confiance wait keycloak/keycloak --for=condition=Ready --timeout=900s >/dev/null || echec "Keycloak non prêt"
  kubectl -n confiance wait keycloakrealmimport/royaume-tranche --for=condition=Done --timeout=1200s >/dev/null || echec "royaume non importé"
  echo "  Keycloak prêt, royaume kongruenz-tranche importé"
}

# jeton <client> <données…> : jeton d'accès du royaume de test (par le port de l'hôte de Keycloak).
jeton_brut() {
  curl -s --max-time 20 "http://127.0.0.1:$(port_hote 30080)/realms/kongruenz-tranche/protocol/openid-connect/token" -d "client_id=$1" "${@:2}" \
    | python3 -c 'import json,sys; print(json.load(sys.stdin).get("access_token") or "ECHEC")' 2>/dev/null || echo ECHEC
}
lire_royaume() { kubectl -n confiance get secret royaume-essai -o jsonpath="{.data.$1}" | base64 -d; }

sec() { kubectl -n "$1" get secret "$2" -o jsonpath="{.data.$3}" | base64 -d; }

# garage_ouvrir : port-forward vers Garage (le chemin kubelet, pas le réseau des pods) ; jetons et
# clés passés par fichiers de configuration curl (droits 600), jamais en argument.
PF_GARAGE=""
garage_ouvrir() {
  [ -n "$PF_GARAGE" ] && kill "$PF_GARAGE" 2>/dev/null
  kubectl -n donnees port-forward pod/garage-0 13903:3903 13900:3900 >"$T/pf-garage.log" 2>&1 & PF_GARAGE=$!
  timeout 30 bash -c 'until nc -z 127.0.0.1 13903 2>/dev/null && nc -z 127.0.0.1 13900 2>/dev/null; do sleep 1; done' || echec "port-forward de Garage"
  ( umask 077; printf 'header = "Authorization: Bearer %s"\n' "$(sec donnees garage-admin jeton)" >"$T/garage-admin.curl" )
}
garage_fermer() { [ -n "$PF_GARAGE" ] && kill "$PF_GARAGE" 2>/dev/null; PF_GARAGE=""; return 0; }
admin() {  # <point d'API v2> [corps JSON sur l'entrée standard]
  curl -s -f --max-time 20 -K "$T/garage-admin.curl" -H 'Content-Type: application/json' "http://127.0.0.1:13903/v2/$1" "${@:2}"
}
s3() {  # <bucket dont on prend la clé> <méthode> <chemin> [options curl] → code HTTP
  # Les buckets des sauvegardes vivent dans le Garage hors de la grappe (story 4.6, ADR-020).
  local port=13900
  case "$1" in archives-base | sauvegardes-confiance) port="$KZ_SAUVEGARDES_PORT" ;; esac
  curl -s -o "$T/s3.out" -w '%{http_code}' --max-time 20 -K "$T/s3-$1.curl" --aws-sigv4 "aws:amz:garage:s3" -X "$2" "http://127.0.0.1:$port/$3" "${@:4}"
}

# garage_buckets : les buckets de la grappe, une clé chacun, importée depuis les secrets SOPS (Garage
# ne crée pas les identifiants : ils naissent chiffrés, hors de Garage). Rejouable : ce qui existe
# reste. Les buckets des sauvegardes (archives-base, sauvegardes-confiance) vivent dans le Garage
# hors de la grappe (story 4.6, ADR-020 ; harness/sauvegardes.sh).
BUCKETS="fichiers:donnees/garage-fichiers preuves:donnees/garage-preuves"
garage_buckets() {
  admin GetClusterStatus | python3 -c 'import json,sys; d=json.load(sys.stdin); n=d["nodes"]; assert len(n)==1 and n[0]["isUp"], d; print("  Garage : un nœud, en ligne, disposition", d["layoutVersion"])' \
    || echec "état de Garage"
  local b nom ref ns s id bid
  for b in $BUCKETS; do
    nom="${b%%:*}"; ref="${b#*:}"; ns="${ref%%/*}"; s="${ref#*/}"; id="$(sec "$ns" "$s" ACCESS_KEY_ID)"
    if ! admin "GetKeyInfo?id=$id" >/dev/null 2>&1; then
      { echo "$id"; sec "$ns" "$s" ACCESS_SECRET_KEY; echo; } \
        | python3 -c 'import json,sys; i,k=sys.stdin.read().split(); print(json.dumps({"accessKeyId":i,"secretAccessKey":k,"name":sys.argv[1]}))' "cle-$nom" \
        | admin ImportKey --data-binary @- >/dev/null || echec "import de la clé du bucket $nom"
    fi
    bid="$(admin "GetBucketInfo?globalAlias=$nom" 2>/dev/null | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])' 2>/dev/null)" \
      || bid="$(printf '{"globalAlias":"%s"}' "$nom" | admin CreateBucket --data-binary @- | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])')" \
      || echec "création du bucket $nom"
    printf '{"bucketId":"%s","accessKeyId":"%s","permissions":{"read":true,"write":true,"owner":false}}' "$bid" "$id" \
      | admin AllowBucketKey --data-binary @- >/dev/null || echec "droit de la clé sur $nom"
    ( umask 077; printf 'user = "%s:%s"\n' "$id" "$(sec "$ns" "$s" ACCESS_SECRET_KEY)" >"$T/s3-$nom.curl" )
    echo "  bucket $nom : clé propre ($ns/$s)"
  done
}

# os_attendre : l'OS déployé par Flux tourne l'image de l'empreinte poussée.
os_attendre() {
  etape "OS d'associé par Flux (zone 1)"
  attendre_ks 900s os-zone-1
  kubectl -n os wait helmrelease/os --for=condition=Ready --timeout=300s >/dev/null || echec "HelmRelease de l'OS non prête"
  [ -n "${IMAGE_OS_EMPREINTE:-}" ] || IMAGE_OS_EMPREINTE="$(python3 -c 'import yaml,sys; print(yaml.safe_load(open(sys.argv[1]))["os-associe"]["image"]["empreinte"])' "$T/image-os.yaml")"
  # Un pod démarré à l'empreinte poussée (rejeu de la livraison : un nouveau ReplicaSet le porte).
  # shellcheck disable=SC2016
  timeout 300 bash -c 'until kubectl -n os get pod -l app.kubernetes.io/name=os-associe -o jsonpath="{range .items[*]}{.status.containerStatuses[0].started} {.spec.containers[0].image}{\"\n\"}{end}" 2>/dev/null | grep -q "^true .*@$1\$"; do sleep 3; done' _ "$IMAGE_OS_EMPREINTE" \
    || { kubectl -n os get pod -o wide; kubectl -n os describe pod -l app.kubernetes.io/name=os-associe | tail -20; echec "aucun pod de l'OS démarré à l'empreinte poussée $IMAGE_OS_EMPREINTE"; }
  # Le pod de l'OS n'est jamais prêt (E-1) : une mise à jour progressive ne retire donc jamais
  # l'ancien. Les ReplicaSets d'une autre empreinte sont retirés ici (attente-4.5.md, E-5).
  local rs
  for rs in $(kubectl -n os get rs -l app.kubernetes.io/name=os-associe -o jsonpath='{range .items[*]}{.metadata.name}={.spec.template.spec.containers[0].image}{"\n"}{end}' | grep -v "@$IMAGE_OS_EMPREINTE\$" | cut -d= -f1); do
    kubectl -n os delete rs "$rs" --wait=true --timeout=120s >/dev/null || echec "ancien ReplicaSet $rs"
    echo "  ancien ReplicaSet retiré : $rs (E-5)"
  done
  timeout 180 bash -c 'until [ "$(kubectl -n os get pod -l app.kubernetes.io/name=os-associe --no-headers 2>/dev/null | wc -l)" = 1 ]; do sleep 3; done' \
    || { kubectl -n os get pod -o wide; echec "plus d'un pod de l'OS après retrait des anciens"; }
  local spec vu id_vu id_pousse
  spec="$(kubectl -n os get pod -l app.kubernetes.io/name=os-associe -o jsonpath='{.items[0].spec.containers[0].image}')"
  vu="$(kubectl -n os get pod -l app.kubernetes.io/name=os-associe -o jsonpath='{.items[0].status.containerStatuses[0].imageID}')"
  [ "${spec##*@}" = "$IMAGE_OS_EMPREINTE" ] || echec "Flux a posé ${spec##*@}, l'empreinte poussée est $IMAGE_OS_EMPREINTE"
  # Une même image poussée plusieurs fois a plusieurs empreintes de manifeste ; le nœud en garde une
  # par image et `imageID` montre la première. On compare donc l'image elle-même, sur le nœud.
  id_vu="$(docker exec "k3d-$KZ_GRAPPE-server-0" crictl inspecti "$vu" 2>/dev/null | python3 -c 'import json,sys; print(json.load(sys.stdin)["status"]["id"])' 2>/dev/null)"
  id_pousse="$(docker exec "k3d-$KZ_GRAPPE-server-0" crictl inspecti "$spec" 2>/dev/null | python3 -c 'import json,sys; print(json.load(sys.stdin)["status"]["id"])' 2>/dev/null)"
  echo "  pod de l'OS démarré ; spécification @${spec##*@} ; image du conteneur ${id_vu:-illisible}"
  [ -n "$id_vu" ] && [ "$id_vu" = "$id_pousse" ] || echec "le conteneur tourne ${id_vu:-?}, l'empreinte poussée désigne ${id_pousse:-?}"
  echo "  image du pod = image de l'empreinte poussée"
}

# code_os <méthode> <chemin> [options curl] : code HTTP de l'OS par son port déclaré au poste.
code_os() {
  curl -s -o "$T/os.out" -w '%{http_code}' --max-time 8 -X "$1" "http://127.0.0.1:$(port_hote 30081)$2" "${@:3}" 2>/dev/null
}
