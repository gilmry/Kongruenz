#!/usr/bin/env bash
# Autotest de l'étiquette par commit des artefacts OCI (story L.4c, écart à Sluis ADR-047 § 4) :
# une révision propre donne son commit, une révision modifiée, sans commit ou au commit nul n'en
# donne aucune. Story L.5 : une publication sans déploiement (KZ_PUBLIER_SANS_DEV=1) ne pousse que
# l'étiquette du commit et refuse une révision modifiée ; la version d'une pile est propre au commit.
# Joué par harness/autotest.sh et par les mutants déclarés M-L4c-* et M-R-L5-* (sélection script:).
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

# Publication : `flux` remplacé par un faux qui consigne ses appels (aucun registre).
F="$(mktemp -d)"; trap 'rm -rf "$F"' EXIT
printf '#!/bin/sh\necho "$*" >>"%s/appels"\n' "$F" >"$F/flux"; chmod +x "$F/flux"
publie() { # publie <sans dev : 1 ou vide> <révision> → code ; appels dans $F/appels
  : >"$F/appels"; PATH="$F:$PATH" KZ_PUBLIER_SANS_DEV="$1" publier_artefact oci://r/k "$F" s "$2" >/dev/null
}
verdict() { # verdict <libellé> <condition vraie attendue>
  if eval "$2"; then echo "  ✓ $1"; else echo "  ✗ $1 (appels : $(tr '\n' ';' <"$F/appels"))"; r=1; fi
}
publie "" "main@sha1:$c"; verdict "révision propre : étiquette du commit puis « dev »" \
  '[ $? = 0 ] && grep -q "push artifact oci://r/k:$c " "$F/appels" && grep -q "tag artifact oci://r/k:$c --tag dev" "$F/appels"'
publie 1 "main@sha1:$c"; verdict "sans déploiement : étiquette du commit seule, « dev » ne bouge pas" \
  '[ $? = 0 ] && grep -q "push artifact oci://r/k:$c " "$F/appels" && ! grep -q "dev" "$F/appels"'
publie 1 "main@sha1:$c-modifie"; verdict "sans déploiement : révision modifiée refusée, rien de poussé" \
  '[ $? != 0 ] && [ ! -s "$F/appels" ]'

# Version de pile par commit (E-12) : exacte, propre au commit ; unique pour un arbre modifié.
v="$(version_pile 0.1.0 "main@sha1:$c")"
verdict "pile d'un commit propre : $v" '[ "$v" = "0.1.0-g${c:0:12}" ]'
v="$(version_pile 0.1.0 "main@sha1:$c-modifie")"
verdict "pile d'un arbre modifié : $v" '[[ "$v" =~ ^0\.1\.0-modifie\.[0-9]+$ ]]'
# L5-5 : une source épinglée est refusée par la livraison, avant l'amorce Flux.
if source_epinglee "sha256:$c$c" && ! source_epinglee ""; then echo "  ✓ source épinglée reconnue, source libre laissée"
else echo "  ✗ source_epinglee ne distingue pas une source épinglée d'une source libre"; r=1; fi
L="$KZ_RACINE/harness/livrer-applications.sh"
garde="$(grep -n 'source_epinglee "\$emp_src" && echec' "$L" | cut -d: -f1)"
amorce="$(grep -n '^etape "Flux : sources et Kustomizations des applications"' "$L" | cut -d: -f1)"
if [ -n "$garde" ] && [ -n "$amorce" ] && [ "$garde" -lt "$amorce" ] && grep -q 'if \[ -z "\$PUBLIER_SEUL" \]; then' "$L"
then echo "  ✓ livrer-applications refuse une source épinglée avant l'amorce, hors --publier"
else echo "  ✗ livrer-applications n'a pas sa garde L5-5 avant l'amorce Flux"; r=1; fi
exit $r
