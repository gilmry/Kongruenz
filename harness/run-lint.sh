#!/usr/bin/env bash
# Gate `lint` : clippy, avertissements refusés (-D warnings), sur les crates jugés et toutes leurs
# cibles (tests compris). Bloquant. Gate lourd : attend le verrou commun.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
cd "$KZ_RACINE"
# shellcheck disable=SC2046
lourd cargo clippy --quiet $(paquets_juges) --all-targets -- -D warnings \
  || { echo "lint: 🔴 clippy signale un avertissement (voir ci-dessus)."; exit 1; }
echo "lint: 🟢 clippy sans avertissement."
