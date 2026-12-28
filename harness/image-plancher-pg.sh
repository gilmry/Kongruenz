#!/usr/bin/env bash
# Construit la base PostgreSQL du gate migrations (deploiement/images/plancher-pg/Containerfile) :
# l'image officielle PLANCHER_PG_BASE (par empreinte), sans gosu, paquets Alpine mis à niveau, sous
# l'étiquette locale PLANCHER_PG_IMAGE (deploiement/versions.env). Décision du PO du 2026-12-20.
#
# Usage : bash harness/image-plancher-pg.sh   (appelé par harness/run-plancher.sh, sous `lourd`)
#   KZ_PAQUETS_DU  date de la mise à niveau des paquets (défaut : aujourd'hui, UTC) ; la couche est
#                  reprise du cache pour une date déjà construite (poste sans réseau).
# Imprime, en dernière ligne, l'identifiant de l'image (sha256:…). Réseau : la base si elle manque, et
# l'index des paquets Alpine une fois par jour.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
cd "$KZ_RACINE"
source deploiement/versions.env
CF=deploiement/images/plancher-pg/Containerfile
[ -f "$CF" ] || { echo "image-plancher-pg: 🔴 $CF absent" >&2; exit 1; }
grep -qE '^[^ ]+@sha256:[0-9a-f]{64}$' <<<"${PLANCHER_PG_BASE:-}" \
  || { echo "image-plancher-pg: 🔴 PLANCHER_PG_BASE sans empreinte (versions.env)" >&2; exit 1; }
[ -n "${PLANCHER_PG_IMAGE:-}" ] || { echo "image-plancher-pg: 🔴 PLANCHER_PG_IMAGE absente (versions.env)" >&2; exit 1; }
DOCKER_BUILDKIT=1 timeout 1800 docker build --progress=plain \
  --build-arg PLANCHER_PG_BASE="$PLANCHER_PG_BASE" --build-arg PAQUETS_DU="${KZ_PAQUETS_DU:-$(date -u +%Y-%m-%d)}" \
  -f "$CF" -t "$PLANCHER_PG_IMAGE" "$(dirname "$CF")" >"${KZ_IMAGE_JOURNAL:-/dev/null}" 2>&1 \
  || { tail -30 "${KZ_IMAGE_JOURNAL:-/dev/null}" >&2; echo "image-plancher-pg: 🔴 construction" >&2; exit 1; }
docker image inspect "$PLANCHER_PG_IMAGE" --format '{{.Id}}'
