#!/usr/bin/env bash
# Gate `contrat` (ADR-013) : les schémas JSON sont ceux de docs/contrat/openapi.yaml (pas de
# dérive), rien de 0.4.0 n'est retiré ni changé (NFR-E05 ; harness/contrat-non-rupture.py, une ligne
# « ✓ » par règle), puis chaque exemple et contre-exemple est jugé pareil par le schéma et par les types
# Rust, et aucun type de transport n'accepte de texte libre. Bloquant. Gate lourd (cargo).
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
cd "$KZ_RACINE"
python3 harness/contrat-schemas.py \
  || { echo "contrat: 🔴 un schéma dérive d'openapi.yaml (regénérer : python3 harness/contrat-schemas.py --ecrire)."; exit 1; }
python3 harness/contrat-non-rupture.py \
  || { echo "contrat: 🔴 rupture contre 0.4.0 (voir ci-dessus) : arrêt et arbitrage du PO (A-4)."; exit 1; }
lourd cargo test --quiet -p kongruenz-contrat --test contrat \
  || { echo "contrat: 🔴 schéma et types Rust en désaccord (voir ci-dessus)."; exit 1; }
echo "contrat: 🟢 schémas à jour, rien de 0.4.0 rompu, schéma et types d'accord sur chaque exemple."
