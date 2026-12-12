#!/usr/bin/env bash
# Autotest court de la plomberie des applications d'essai (story D.1), joué par les mutants déclarés
# M-D1-* (sélection `script:`) : le gate `rendu` le joue aussi, avec tout le reste (~10 min sur le
# poste chargé). Ici : la plomberie poste-k3d × dev de chaque application jugée conforme, puis chaque
# règle mutée seule rougit avec son code ; et la zone 1 ne rend aucun flux d'application.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
D="$KZ_RACINE/deploiement"; V="$D/tests/verifier_rendu.py"; FLUX="$D/plomberie/flux.yaml"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
r=0
for a in $(python3 -c 'import yaml,sys; print(" ".join(yaml.safe_load(open(sys.argv[1])).get("applications") or {}))' "$FLUX"); do
  kustomize build "$D/plomberie/environnements/dev/poste-k3d/application-$a" >"$T/p.yaml" || { echo "  ✗ $a : rendu"; r=1; continue; }
  if python3 "$V" autotest-application "$T/p.yaml" --flux "$FLUX" --substrat poste-k3d --application "$a" >"$T/s" 2>&1
  then echo "  ✓ $(tail -1 "$T/s")"; else echo "  ✗ $a :"; grep -v '^autotest \[' "$T/s"; r=1; fi
done
kustomize build "$D/plomberie/environnements/dev/poste-k3d/zone-1" >"$T/z.yaml" \
  && python3 "$V" plomberie "$T/z.yaml" --flux "$FLUX" --substrat poste-k3d --zone 1 >/dev/null \
  && echo "  ✓ zone 1 conforme, sans flux d'application" || { echo "  ✗ zone 1"; r=1; }
exit $r
