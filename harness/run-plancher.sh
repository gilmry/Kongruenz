#!/usr/bin/env bash
# Gate `plancher` : le plancher mécanique (exit 0 = 🟢, ≠0 = 🔴).
#   secrets   Gitleaks sur l'arbre de travail et sur l'historique git : bloquant.
#   deny      cargo deny : licences, sources, interdits, alertes de sécurité : bloquant. Les alertes
#             ignorées le sont dans deny.toml, chacune avec sa raison (plan de vulnérabilités, 03b).
#   sbom      CycloneDX depuis Cargo.lock (cargo cyclonedx), rattaché au commit : bloquant si vide.
#   images    vulnérabilités des conteneurs (lettre, point 5) : Trivy analyse chaque image épinglée
#             de deploiement/versions.env (variables *_IMAGE et *_IMAGES), sous le verrou commun ;
#             harness/juge-images.py rougit sur une faille critique ou haute corrigeable hors
#             exception datée (deploiement/exceptions-images.yaml : raison et échéance, délai du
#             plan 03b). L'image de l'OS (Containerfile de la racine, story 4.5) est construite par
#             harness/image-os.sh, analysée comme les autres, et sa nomenclature CycloneDX écrite ;
#             la base du gate migrations (deploiement/images/plancher-pg) est construite par
#             harness/image-plancher-pg.sh et analysée de même (PLANCHER_PG_IMAGE) ;
#             tout autre Containerfile ou Dockerfile, non analysé, rougit.
#   migrations  chaque montée a sa descente, rejouées montée, descente, montée sur une base
#             jetable, schéma identique (harness/plancher-migrations.sh) ; à vide s'il n'y en a pas.
# Rapports : harness/rapports/plancher/ (ignoré par git). Réseau : cargo deny met à jour la base
# des alertes ; KZ_DENY_HORS_LIGNE=1 la lit telle quelle (poste sans réseau). Trivy de même :
# KZ_TRIVY_HORS_LIGNE=1 lit sa base locale sans la mettre à jour (sans base locale : rouge).
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
cd "$KZ_RACINE"
RAPPORTS="$KZ_RACINE/harness/rapports/plancher"
rouge() { echo "plancher: 🔴 $*"; exit 1; }
rm -rf "$RAPPORTS" && mkdir -p "$RAPPORTS"
{ git rev-parse HEAD 2>/dev/null || echo "hors-git"
  [ -z "$(git status --porcelain 2>/dev/null)" ] || echo "arbre modifié (non commité)"; } > "$RAPPORTS/commit.txt"

GL=(--config "$KZ_RACINE/harness/gitleaks.toml" --no-banner --redact --report-format json)
gitleaks dir . "${GL[@]}" --report-path "$RAPPORTS/secrets.json" >/dev/null 2>&1 \
  || rouge "secrets : secret détecté (rapport masqué : harness/rapports/plancher/secrets.json)."
if [ "$(git rev-parse --show-toplevel 2>/dev/null || true)" = "$KZ_RACINE" ]; then
  gitleaks git . "${GL[@]}" --report-path "$RAPPORTS/secrets-historique.json" >/dev/null 2>&1 \
    || rouge "secrets : secret détecté dans l'historique git (rapport masqué : secrets-historique.json)."
fi
echo "  ✓ secrets : aucun"

DENY=(check)
[ "${KZ_DENY_HORS_LIGNE:-0}" = 1 ] && DENY=(--offline check)
cargo deny "${DENY[@]}" ${KZ_DENY_CONTROLES:-} > "$RAPPORTS/deny.txt" 2>&1 \
  || { grep -E '^error' "$RAPPORTS/deny.txt" | sort | uniq -c | head -20; rouge "deny : licence, source ou alerte refusée (harness/rapports/plancher/deny.txt)."; }
echo "  ✓ deny : licences, sources, interdits, alertes"

if [ "${KZ_SBOM:-1}" = 1 ]; then
  cargo cyclonedx --format json --override-filename sbom >/dev/null 2>&1 || rouge "sbom : cargo cyclonedx a échoué."
  n=0
  while IFS= read -r f; do
    mv "$f" "$RAPPORTS/$(dirname "$f" | tr '/' '_' | sed 's/^\._*//')-sbom.cdx.json"; n=$((n + 1))
  done < <(find . -name sbom.json -path '*/sbom.json' -not -path './target/*')
  [ "$n" -gt 0 ] || rouge "sbom : aucune nomenclature produite."
  echo "  ✓ sbom : $n nomenclature(s) CycloneDX"
fi
VERSIONS="$KZ_RACINE/deploiement/versions.env"
images=()
[ -f "$VERSIONS" ] && mapfile -t images < <(sed -n -E 's/^[A-Z0-9_]+_IMAGES?=//p' "$VERSIONS" | tr -d "\"'" | tr ' ' '\n' | sed '/^$/d' | sort -u)
PG_CF=deploiement/images/plancher-pg/Containerfile
# Seul le Containerfile de la racine (image de l'OS, story 4.5) est construit et analysé ; tout autre
# Containerfile ou Dockerfile rougit tant qu'il n'est pas branché ici.
for f in Containerfile Dockerfile; do
  while IFS= read -r c; do
    [ "$c" = ./Containerfile ] && continue
    # Base du gate migrations (décision du PO du 2026-12-20) : construite et analysée plus bas.
    [ "$c" = "./$PG_CF" ] && continue
    # Story D.1 : un Containerfile qui déclare en première ligne `# plancher: <VARIABLE>` est accepté
    # si cette variable de versions.env épingle son image par empreinte : elle est analysée plus bas
    # comme les autres. Sinon, ou si la variable manque, rouge.
    v="$(sed -n -E '1s/^# plancher: ([A-Z0-9_]+_IMAGE)$/\1/p' "$c")"
    if [ -n "$v" ] && grep -qE "^$v=[^ ]+@sha256:[0-9a-f]{64}$" "$VERSIONS" 2>/dev/null; then continue; fi
    rouge "images : $c existe mais son image n'est pas analysée par le plancher ; la brancher ici (story 4.5)."
  done < <(find . \( -path ./target -o -path ./.git \) -prune -o -type f -name "$f*" -print)
done
IMAGE_OS=""
if [ -f Containerfile ]; then
  IMAGE_OS="kongruenz/os-associe:plancher"
  KZ_IMAGE_JOURNAL="$RAPPORTS/image-os.log" lourd bash "$KZ_RACINE/harness/image-os.sh" "$IMAGE_OS" > "$RAPPORTS/image-os.id" \
    || rouge "images : construction de l'image de l'OS (harness/rapports/plancher/image-os.log)."
  images+=("$IMAGE_OS")
  echo "  ✓ image de l'OS construite : $(tail -1 "$RAPPORTS/image-os.id")"
fi
# Base PostgreSQL du gate migrations (décision du PO du 2026-12-20, « Retirer gosu ») : l'image officielle
# PLANCHER_PG_BASE sans gosu, paquets mis à niveau, construite sous PLANCHER_PG_IMAGE, qui est déjà dans
# la liste (motif *_IMAGE) : c'est elle, et non l'officielle, qu'analyse Trivy et que rejoue le gate.
if [ -f "$PG_CF" ]; then
  KZ_IMAGE_JOURNAL="$RAPPORTS/image-plancher-pg.log" lourd bash "$KZ_RACINE/harness/image-plancher-pg.sh" > "$RAPPORTS/image-plancher-pg.id" \
    || rouge "images : construction de la base du gate migrations (harness/rapports/plancher/image-plancher-pg.log)."
  echo "  ✓ base du gate migrations construite, sans gosu : $(tail -1 "$RAPPORTS/image-plancher-pg.id")"
fi
if [ "${#images[@]}" -gt 0 ]; then
  command -v trivy >/dev/null || rouge "images : trivy absent (deploiement/versions.env : TRIVY_VERSION)."
  HORS_LIGNE=()
  [ "${KZ_TRIVY_HORS_LIGNE:-0}" = 1 ] && HORS_LIGNE=(--skip-db-update --skip-java-db-update --offline-scan)
  TRIVY=(trivy image --quiet --format json --scanners vuln --timeout 15m "${HORS_LIGNE[@]}")
  mkdir -p "$RAPPORTS/images"; : > "$RAPPORTS/images.txt"
  for img in "${images[@]}"; do
    nom="$(tr -c 'A-Za-z0-9._\n-' '_' <<<"${img%%@*}").json"
    printf '%s\t%s\n' "$img" "$nom" >> "$RAPPORTS/images.txt"
    lourd "${TRIVY[@]}" --output "$RAPPORTS/images/$nom" "$img" > "$RAPPORTS/images/${nom%.json}.log" 2>&1 \
      || { tail -5 "$RAPPORTS/images/${nom%.json}.log"; rouge "images : Trivy n'a pas analysé $img (base absente hors ligne ? réseau ?)."; }
  done
  if [ -n "$IMAGE_OS" ]; then  # nomenclature de l'image de l'OS : paquets de la base et binaire
    lourd trivy image --quiet --format cyclonedx --timeout 15m "${HORS_LIGNE[@]}" --output "$RAPPORTS/images/os-associe.cdx.json" "$IMAGE_OS" \
      > "$RAPPORTS/images/os-associe.cdx.log" 2>&1 || rouge "images : nomenclature de l'image de l'OS (Trivy)."
    python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d.get("bomFormat")=="CycloneDX" and d.get("components"), "vide"' \
      "$RAPPORTS/images/os-associe.cdx.json" 2>/dev/null || rouge "images : nomenclature de l'image de l'OS vide."
    echo "  ✓ nomenclature CycloneDX de l'image de l'OS : images/os-associe.cdx.json"
  fi
  juge=0
  python3 "$KZ_RACINE/harness/juge-images.py" --rapports "$RAPPORTS/images" --images "$RAPPORTS/images.txt" \
    --exceptions "$KZ_RACINE/deploiement/exceptions-images.yaml" > "$RAPPORTS/images.verdict.txt" 2>&1 || juge=$?
  cat "$RAPPORTS/images.verdict.txt"
  [ "$juge" -eq 0 ] || rouge "images : faille critique ou haute corrigeable, ou exception invalide (harness/rapports/plancher/images.verdict.txt)."
else
  echo "  ✓ images : aucune image épinglée (deploiement/versions.env), rien à analyser"
fi

bash "$KZ_RACINE/harness/plancher-migrations.sh" || rouge "migrations : non réversibles (voir ci-dessus)."
echo "plancher: 🟢 rapports : harness/rapports/plancher/"
