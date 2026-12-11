#!/usr/bin/env bash
# Gate `unit` : cargo test sur les crates jugés (unitaires, tests de propriété, BDD en Rust).
# Bloquant. Gate lourd : attend le verrou commun.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
cd "$KZ_RACINE"
# shellcheck disable=SC2046
lourd cargo test --quiet $(paquets_juges) \
  || { echo "unit: 🔴 un test échoue (voir ci-dessus)."; exit 1; }
echo "unit: 🟢 tests verts."
