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
