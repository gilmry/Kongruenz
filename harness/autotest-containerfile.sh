#!/usr/bin/env bash
# Gate `harnais`, partie courte : le plancher rougit sur un Containerfile dont l'image n'est pas
# analysée (lettre, point 5 ; story D.1). Séparé de harness/autotest.sh pour qu'un mutant de cette
# règle se joue sous le délai d'un mutant (M-R-LETTRE-5-5).
set -uo pipefail
H="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
echec=0
ok() { echo "  ✓ $1"; }
ko() { echo "  ✗ $1"; echec=1; }
source "$H/mini-depot.sh"
P=(env KZ_RACINE="$T/d" KZ_DENY_HORS_LIGNE=1 KZ_DENY_CONTROLES="licenses bans sources" KZ_SBOM=0)
mini
printf 'FROM scratch\n' > "$T/d/mini-domain/Containerfile"
s="$("${P[@]}" bash "$T/d/harness/run-plancher.sh" 2>&1)"; c=$?
if [ "$c" -ne 0 ] && grep -q "images" <<<"$s"; then ok "plancher : Containerfile sans analyse d'image → rouge « images »"; else ko "plancher : Containerfile non analysé non vu (code $c)"; fi
# Story D.1 : un Containerfile qui se déclare analysé par une variable absente de versions.env reste rouge.
mini
printf '# plancher: FICTIVE_IMAGE\nFROM scratch\n' > "$T/d/mini-domain/Containerfile"
s="$("${P[@]}" bash "$T/d/harness/run-plancher.sh" 2>&1)"; c=$?
if [ "$c" -ne 0 ] && grep -q "images" <<<"$s"; then ok "plancher : Containerfile déclaré par une variable absente → rouge « images »"; else ko "plancher : Containerfile déclaré sans image épinglée non vu (code $c)"; fi
exit "$echec"
