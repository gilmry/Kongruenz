#!/usr/bin/env bash
# CI locale : l'entrée unique qui rejoue tous les gates bloquants, mêmes commandes qu'une CI
# hébergée (les minutes hébergées sont payantes : on boucle ici). S'arrête au premier rouge et nomme
# le gate fautif. Les gates lourds (compilation) attendent chacun le verrou commun du poste.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"; H="$ROOT/harness"
source "$ROOT/harness/commun.sh"
run() {
  local nom="$1"; shift
  echo ""; echo "▶ $nom"
  "$@" || { local c=$?; echo ""; echo "ci: 🔴 gate « $nom » rouge (code $c)."; exit "$c"; }
}
run verify   bash "$ROOT/harness/verify.sh"        # formatage, pureté des domaines, fichiers de sécurité
run plancher bash "$ROOT/harness/run-plancher.sh"  # secrets, cargo deny, SBOM
run lint     bash "$ROOT/harness/run-lint.sh"      # clippy -D warnings
run unit     bash "$ROOT/harness/run-tests.sh"     # cargo test
run contrat  bash "$ROOT/harness/run-contrat.sh"   # ADR-013 : schémas et types d'accord
run doc-vivante bash "$ROOT/harness/run-doc-vivante.sh" # T.1 : chaque scénario lié à un test qui existe
run mutants  bash "$ROOT/harness/run-mutants.sh"   # mutants déclarés
run harnais  lourd bash "$ROOT/harness/autotest.sh" # les gates savent rougir
echo ""; echo "ci: 🟢 tous les gates bloquants sont verts."
