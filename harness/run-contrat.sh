#!/usr/bin/env bash
# Gate `contrat` (ADR-013) : les schémas JSON sont ceux de docs/contrat/openapi.yaml (pas de
# dérive), puis chaque exemple et contre-exemple est jugé pareil par le schéma et par les types
# Rust, et aucun type de transport n'accepte de texte libre. Bloquant. Gate lourd (cargo).
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
cd "$KZ_RACINE"
python3 harness/contrat-schemas.py \
  || { echo "contrat: 🔴 un schéma dérive d'openapi.yaml (regénérer : python3 harness/contrat-schemas.py --ecrire)."; exit 1; }
lourd cargo test --quiet -p kongruenz-contrat --test contrat \
  || { echo "contrat: 🔴 schéma et types Rust en désaccord (voir ci-dessus)."; exit 1; }
echo "contrat: 🟢 schémas à jour, schéma et types d'accord sur chaque exemple."
