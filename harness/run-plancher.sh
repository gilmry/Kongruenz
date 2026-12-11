#!/usr/bin/env bash
# Gate `plancher` : le plancher mécanique (exit 0 = 🟢, ≠0 = 🔴).
#   secrets   Gitleaks sur l'arbre de travail et sur l'historique git : bloquant.
#   deny      cargo deny : licences, sources, interdits, alertes de sécurité : bloquant. Les alertes
#             ignorées le sont dans deny.toml, chacune avec sa raison (plan de vulnérabilités, 03b).
#   sbom      CycloneDX depuis Cargo.lock (cargo cyclonedx), rattaché au commit : bloquant si vide.
# Rapports : harness/rapports/plancher/ (ignoré par git). Réseau : cargo deny met à jour la base
# des alertes ; KZ_DENY_HORS_LIGNE=1 la lit telle quelle (poste sans réseau).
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
echo "plancher: 🟢 rapports : harness/rapports/plancher/"
