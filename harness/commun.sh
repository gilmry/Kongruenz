# shellcheck shell=bash
# Réglages communs aux gates (sourcé, jamais exécuté seul).
#
# KZ_RACINE : racine du dépôt jugé (défaut : ce dépôt). L'autotest du harnais la pointe sur un
#             mini-dépôt jetable pour prouver qu'un gate sait rougir.
# KZ_VERROU : verrou commun des gates lourds, partagé avec les autres projets du poste.
#             flock -o : le verrou n'est pas hérité par les processus fils.
# KZ_VERROU_PLACES : nombre de gates lourds simultanés (défaut 2, décision du PO du 2026-12-12 :
#             gestudio et Carnet n'en ont plus besoin pour le moment). La place 1 est KZ_VERROU
#             lui-même, celle que prennent les autres projets ; la place n est KZ_VERROU.n.
# CARGO_BUILD_JOBS, CARGO_PROFILE_DEV_DEBUG : sobriété du poste, surchargeables.
KZ_RACINE="${KZ_RACINE:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
KZ_VERROU="${KZ_VERROU:-$HOME/.cache/gates-lourds.lock}"
KZ_VERROU_PLACES="${KZ_VERROU_PLACES:-2}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_TERM_COLOR="${CARGO_TERM_COLOR:-never}"

# verrouille <commande…> : attend une place libre du verrou commun, puis joue la commande.
# flock -n -E 197 : une place prise rend 197, on essaie la suivante, puis on recommence.
verrouille() {
  mkdir -p "$(dirname "$KZ_VERROU")"
  local i f c
  while :; do
    for ((i = 1; i <= KZ_VERROU_PLACES; i++)); do
      f="$KZ_VERROU"; [ "$i" -gt 1 ] && f="$KZ_VERROU.$i"
      c=0; flock -n -E 197 -o "$f" "$@" || c=$?
      [ "$c" -ne 197 ] && return "$c"
    done
    sleep 2
  done
}

# lourd <commande…> : attend une place du verrou commun, puis joue la commande en priorité basse.
lourd() {
  verrouille nice -n 19 "$@"
}

# paquets_juges : les « -p <crate> » du workspace, moins les crates écartés par
# harness/hors-tranche.txt (une ligne « crate : raison » ; # commente).
paquets_juges() {
  local exclus=""
  [ -f "$KZ_RACINE/harness/hors-tranche.txt" ] \
    && exclus="$(sed -e 's/#.*//' -e 's/[[:space:]]*:.*//' -e '/^[[:space:]]*$/d' "$KZ_RACINE/harness/hors-tranche.txt")"
  cargo metadata --format-version 1 --no-deps --manifest-path "$KZ_RACINE/Cargo.toml" \
    | python3 -c '
import json, sys
exclus = set(sys.argv[1].split())
for p in json.load(sys.stdin)["packages"]:
    if p["name"] not in exclus:
        print("-p", p["name"])' "$exclus"
}

# etiquette_commit <révision> : l'étiquette par commit d'un artefact OCI (story L.4c, décision du PO
# du 2026-12-15, écart à Sluis ADR-047 § 4 fermé) : le commit (40 hexadécimaux) d'une révision
# « <branche>@sha1:<commit> » propre ; rien, et 1, pour une révision « -modifie » ou sans commit.
# L'exécutant de Sluis n'épingle que l'étiquette du commit autorisé : un arbre modifié n'en a pas.
etiquette_commit() {
  local c="${1##*@sha1:}"
  [[ "$1" == *@sha1:* && "$c" =~ ^[0-9a-f]{40}$ && "$c" != 0000000000000000000000000000000000000000 ]] || return 1
  printf '%s\n' "$c"
}

# publier_artefact <dépôt oci, sans étiquette> <dossier> <source> <révision> : une révision propre
# est poussée sous l'étiquette de son commit, puis ce même artefact reçoit l'étiquette « dev » ;
# l'étiquette du commit ne désigne donc jamais que ce qui a été poussé depuis lui. Une révision
# modifiée n'est poussée que sous « dev ». Un même commit repoussé (secrets régénérés) remplace
# l'artefact de son étiquette.
# KZ_PUBLIER_SANS_DEV=1 (story L.5) : publier sans déployer. Seule l'étiquette du commit est poussée,
# « dev » ne bouge pas : une source qui suit « dev » reste où elle est, et c'est l'exécutant de Sluis
# qui déploie ce commit après un consentement nommé. Une révision modifiée, sans étiquette, est
# alors refusée (rien à publier).
publier_artefact() {
  local depot="$1" e
  if e="$(etiquette_commit "$4")"; then
    timeout 120 flux push artifact "$depot:$e" --path="$2" --source="$3" --revision="$4" || return 1
    [ "${KZ_PUBLIER_SANS_DEV:-}" = 1 ] && { echo "étiquette « dev » laissée en place (publication sans déploiement)"; return 0; }
    timeout 120 flux tag artifact "$depot:$e" --tag dev || return 1
  elif [ "${KZ_PUBLIER_SANS_DEV:-}" = 1 ]; then
    echo "révision $4 : arbre modifié ou sans commit, rien à publier sans déploiement"; return 1
  else
    echo "révision $4 : arbre modifié ou sans commit, aucune étiquette par commit"
    timeout 120 flux push artifact "$depot:dev" --path="$2" --source="$3" --revision="$4" || return 1
  fi
}

# version_pile <version de base> <révision> : la version d'une pile Helm d'application (story L.5,
# attente-4.5 E-12, fiche du 2026-12-15 n° 2). Une pile repoussée sous la même version reste
# l'ancienne chez Flux (source-controller compare la version, pas le contenu) : chaque commit
# propre a donc sa version, « <base>-g<12 premiers caractères du commit> », épinglée exactement par
# la HelmRelease de l'artefact de ce commit ; une révision modifiée reçoit une version unique,
# « <base>-modifie.<secondes depuis l'époque> ». Une plage de versions ne convient pas : elle
# prendrait la pré-version la plus haute dans l'ordre de SemVer (lexical), pas celle du commit.
version_pile() {
  local e
  if e="$(etiquette_commit "$2")"; then printf '%s-g%s\n' "$1" "${e:0:12}"
  else printf '%s-modifie.%s\n' "$1" "$(date +%s)"; fi
}

# source_epinglee <spec.ref.digest lu sur la grappe> : vrai si une demande consentie a épinglé la
# source (story L.5) ; le harnais ne lève jamais cet épinglage (arrêt L5-5, décision du PO du
# 2026-12-16) : on publie (--publier), puis on fait demander et consentir.
source_epinglee() {
  [ -n "${1:-}" ]
}
