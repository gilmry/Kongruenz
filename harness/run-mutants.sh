#!/usr/bin/env bash
# Gate `mutants` : mutants déclarés (tests/mutants/catalogue.toml), joués sur une copie du dépôt.
# Bloquant. MUTANTS_BASE=<commit> ne joue que les mutants dont le fichier a changé depuis ce commit.
# Gate lourd : attend le verrou commun. Décision : skills/ADR-mutants-declares.md (dépôt Foyer).
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
lourd python3 "$KZ_RACINE/harness/mutants.py" --racine "$KZ_RACINE" ${MUTANTS_BASE:+--base "$MUTANTS_BASE"} "$@"
