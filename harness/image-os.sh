#!/usr/bin/env bash
# Construit l'image de l'OS d'associé (story 4.5) depuis le Containerfile de la racine.
#
# Contexte de construction : les seuls fichiers SUIVIS par git (Cargo.toml, Cargo.lock, crates/,
# modules/, apps/, docs/contrat/schemas/ que lit associe-http à la compilation), contenu de l'arbre
# de travail. Aucune clé locale, aucun `target/`, aucun rapport
# n'entre dans l'image. Bases : OS_CONSTRUCTEUR_IMAGE et OS_BASE_IMAGE de deploiement/versions.env.
#
# Usage : bash harness/image-os.sh [<étiquette locale>]   (défaut : kongruenz/os-associe:construit)
# Imprime, en dernière ligne, l'identifiant de l'image (sha256:…). Lourd : ne l'appeler que sous le
# verrou commun (fonction `lourd` de harness/commun.sh), sans le reprendre ici.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
cd "$KZ_RACINE"
source deploiement/versions.env
ETIQUETTE="${1:-kongruenz/os-associe:construit}"
[ -f Containerfile ] || { echo "image-os: 🔴 Containerfile absent" >&2; exit 1; }
CANAL="$(sed -n -E 's/^channel *= *"([0-9.]+)"/\1/p' rust-toolchain.toml)"
[ -n "$CANAL" ] || { echo "image-os: 🔴 canal de rust-toolchain.toml illisible" >&2; exit 1; }
for v in OS_CONSTRUCTEUR_IMAGE OS_BASE_IMAGE; do
  grep -q '@sha256:' <<<"${!v:-}" || { echo "image-os: 🔴 $v sans empreinte (versions.env)" >&2; exit 1; }
done
CTX="$(mktemp -d)"; trap 'rm -rf "$CTX"' EXIT
git ls-files -z -- Cargo.toml Cargo.lock crates modules apps docs/contrat/schemas | tar --null -T - -cf - | tar -C "$CTX" -xf -
cp Containerfile "$CTX/"
DOCKER_BUILDKIT=1 timeout 3600 docker build --progress=plain \
  --build-arg OS_CONSTRUCTEUR_IMAGE="$OS_CONSTRUCTEUR_IMAGE" --build-arg OS_BASE_IMAGE="$OS_BASE_IMAGE" \
  --build-arg RUSTUP_VERSION="$RUSTUP_VERSION" --build-arg RUSTUP_SHA256="$RUSTUP_SHA256_LINUX_MUSL" \
  --build-arg RUST_CANAL="$CANAL" --build-arg CARGO_BUILD_JOBS="$CARGO_BUILD_JOBS" \
  --label "org.opencontainers.image.revision=$(git rev-parse HEAD 2>/dev/null || echo hors-git)" \
  -f "$CTX/Containerfile" -t "$ETIQUETTE" "$CTX" >"${KZ_IMAGE_JOURNAL:-/dev/null}" 2>&1 || { tail -30 "${KZ_IMAGE_JOURNAL:-/dev/null}" >&2; echo "image-os: 🔴 construction" >&2; exit 1; }
docker image inspect "$ETIQUETTE" --format '{{.Id}}'
