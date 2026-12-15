#!/usr/bin/env bash
# Autotest de l'étiquette par commit des artefacts OCI (story L.4c, écart à Sluis ADR-047 § 4) :
# une révision propre donne son commit, une révision modifiée, sans commit ou au commit nul n'en
# donne aucune. Joué par harness/autotest.sh et par les mutants déclarés M-L4c-* (sélection script:).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
c=0123456789abcdef0123456789abcdef01234567
r=0
attendu() { # attendu <révision> <étiquette attendue, vide = aucune>
  local e s=0; e="$(etiquette_commit "$1")" || s=$?
  if [ -n "$2" ] && [ "$s" -eq 0 ] && [ "$e" = "$2" ]; then echo "  ✓ $1 → $e"
  elif [ -z "$2" ] && [ "$s" -ne 0 ] && [ -z "$e" ]; then echo "  ✓ $1 → aucune étiquette"
  else echo "  ✗ $1 → « $e » (code $s), attendu « ${2:-aucune} »"; r=1; fi
}
attendu "main@sha1:$c" "$c"
attendu "story/L4c@sha1:$c" "$c"
attendu "main@sha1:$c-modifie" ""
attendu "local@sha1:0000000000000000000000000000000000000000" ""
attendu "main@sha1:0123456" ""
attendu "main@sha1:0123456789ABCDEF0123456789ABCDEF01234567" ""
attendu "$c" ""
exit $r
