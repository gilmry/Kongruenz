# shellcheck shell=bash
# Réglages communs aux gates (sourcé, jamais exécuté seul).
#
# KZ_RACINE : racine du dépôt jugé (défaut : ce dépôt). L'autotest du harnais la pointe sur un
#             mini-dépôt jetable pour prouver qu'un gate sait rougir.
# KZ_VERROU : verrou commun des gates lourds, partagé avec les autres projets du poste (un seul
#             gate lourd à la fois). flock -o : le verrou n'est pas hérité par les processus fils.
# CARGO_BUILD_JOBS, CARGO_PROFILE_DEV_DEBUG : sobriété du poste, surchargeables.
KZ_RACINE="${KZ_RACINE:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
KZ_VERROU="${KZ_VERROU:-$HOME/.cache/gates-lourds.lock}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_TERM_COLOR="${CARGO_TERM_COLOR:-never}"

# lourd <commande…> : attend le verrou commun, puis joue la commande en priorité basse.
lourd() {
  mkdir -p "$(dirname "$KZ_VERROU")"
  flock -o "$KZ_VERROU" nice -n 19 "$@"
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
