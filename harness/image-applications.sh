#!/usr/bin/env bash
# Images des applications d'essai (story D.1) : Taginy et Carnet, construites depuis le COMMIT COURANT
# de leur dépôt (`git archive HEAD`, jamais l'arbre de travail : ni fichier non suivi, ni dist/, ni
# node_modules du poste) et étiquetées par ce commit (40 caractères). Les dépôts des applications
# sont lus, jamais écrits.
#
# Usage : bash harness/image-applications.sh [taginy] [carnet]     (sans argument : les deux)
#   TAGINY_DEPOT  dépôt de Taginy  (défaut : ../OpenMajor à côté de ce dépôt)
#   CARNET_DEPOT  dépôt de Carnet  (défaut : ../rmm à côté de ce dépôt)
#   KZ_IMAGES_DELAI  délai d'une construction une fois le verrou pris, en secondes (défaut 3600)
#
# Images produites (nom local, étiquette = commit) :
#   kongruenz-applications/taginy-api:<commit>       backend/Dockerfile de Taginy, tel quel
#   kongruenz-applications/taginy-frontend:<commit>  frontend/Dockerfile de Taginy, tel quel
#                                                    (étape intermédiaire, jamais déployée)
#   kongruenz-applications/taginy-site:<commit>      le site statique de la précédente, servi par
#                                                    nginx non privilégié (deploiement/images/
#                                                    taginy-site/Containerfile, attente-d1 D-2)
#   kongruenz-applications/carnet:<commit>           docker/Dockerfile de Carnet, tel quel
# Chaque construction passe sous le verrou commun (`lourd`) avec un délai. Le Dockerfile du backend
# de Taginy n'accepte pas CARGO_BUILD_JOBS : il est construit par le constructeur classique, borné à
# trois processeurs (cargo lit la borne du cgroup), ce qui revient au même (attente-d1 D-5).
# Sortie : une ligne `<nom>=<image>:<commit> <identifiant>` par image, dans
# $KZ_ETAT_APPLICATIONS/images.env (défaut ~/.local/state/kongruenz-applications, hors du dépôt) et à l'écran.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
VOISIN="$(dirname "$KZ_RACINE")"
TAGINY_DEPOT="${TAGINY_DEPOT:-$VOISIN/OpenMajor}"
CARNET_DEPOT="${CARNET_DEPOT:-$VOISIN/rmm}"
DELAI="${KZ_IMAGES_DELAI:-3600}"
# État local hors du dépôt : le gate plancher passe tout l'arbre au détecteur de secrets.
L="${KZ_ETAT_APPLICATIONS:-${XDG_STATE_HOME:-$HOME/.local/state}/kongruenz-applications}"; mkdir -p "$L"; chmod 700 "$L"
SORTIE="$L/images.env"
echec() { echo "images-applications: 🔴 $*"; exit 1; }
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
apps=("$@"); [ ${#apps[@]} -gt 0 ] || apps=(taginy carnet)

# sources <dépôt> <dossier> : l'arbre du commit courant, extrait ; écrit le commit sur la sortie.
sources() {
  local c; c="$(git -C "$1" rev-parse HEAD)" || echec "$1 n'est pas un dépôt git"
  mkdir -p "$2"; git -C "$1" archive --format=tar HEAD | tar -C "$2" -xf - || echec "extraction de $1 @ $c"
  echo "$c"
}
noter() {  # noter <nom> <image:étiquette>
  local id; id="$(docker image inspect "$2" --format '{{.Id}}')" || echec "image $2 absente après construction"
  touch "$SORTIE"; grep -v "^$1=" "$SORTIE" >"$T/s" || true; echo "$1=$2 $id" >>"$T/s"; mv "$T/s" "$SORTIE"
  echo "  $1 : $2 ($id)"
}
construire() {  # construire <journal> <docker build…>
  # Le délai ne court qu'une fois la place du verrou prise (l'attente du verrou est bornée à part, 2 h).
  local j="$1"; shift
  timeout 10800 bash -c 'source "$1"; shift; lourd timeout "$@"' _ "$KZ_RACINE/harness/commun.sh" "$DELAI" "$@" >"$j" 2>&1 \
    || { tail -30 "$j"; echec "construction : $(tail -1 "$j")"; }
}
PAQUETS_DU="$(date -u +%Y-%m-%d)"

for app in "${apps[@]}"; do
  case "$app" in
  taginy)
    echo "▶ Taginy ($TAGINY_DEPOT)"
    c="$(sources "$TAGINY_DEPOT" "$T/taginy")"; echo "  commit $c"
    api="kongruenz-applications/taginy-api:$c"
    # Constructeur classique : seule façon de borner les tâches de cargo sans modifier le Dockerfile.
    construire "$L/taginy-api.log" env DOCKER_BUILDKIT=0 docker build --cpu-period 100000 --cpu-quota 300000 \
      --build-arg PAQUETS_DU="$PAQUETS_DU" -t "$api" "$T/taginy/backend"
    noter TAGINY_API "$api"
    # PUBLIC_API_URL vide : le site appelle l'API sur sa propre origine (/api), que nginx relaie.
    front="kongruenz-applications/taginy-frontend:$c"
    construire "$L/taginy-frontend.log" docker build --build-arg PUBLIC_API_URL= --build-arg PAQUETS_DU="$PAQUETS_DU" \
      -t "$front" "$T/taginy/frontend"
    noter TAGINY_FRONTEND "$front"
    site="kongruenz-applications/taginy-site:$c"
    construire "$L/taginy-site.log" docker build --build-arg TAGINY_FRONTEND="$front" \
      -f "$KZ_RACINE/deploiement/images/taginy-site/Containerfile" -t "$site" "$KZ_RACINE/deploiement/images/taginy-site"
    noter TAGINY_SITE "$site"
    ;;
  carnet)
    echo "▶ Carnet ($CARNET_DEPOT)"
    c="$(sources "$CARNET_DEPOT" "$T/carnet")"; echo "  commit $c"
    img="kongruenz-applications/carnet:$c"
    construire "$L/carnet.log" docker build --build-arg CARGO_BUILD_JOBS=3 -f "$T/carnet/docker/Dockerfile" -t "$img" "$T/carnet"
    noter CARNET "$img"
    ;;
  *) echec "application inconnue : $app (taginy, carnet)" ;;
  esac
done
echo "images-applications: 🟢 $SORTIE"
