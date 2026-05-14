#!/usr/bin/env bash
# Session start — banner, warn sur branche protégée, check binaires essentiels.

set -euo pipefail

cat <<'BANNER' >&2

╔═══════════════════════════════════════════════════════════════════╗
║                      KONGRUENZ — Méthode Maury                     ║
║                                                                    ║
║  Écosystème modulaire Rust • AGPL-3.0 • Explicit Architecture     ║
║  github.com/gilmry/manifest                                        ║
║                                                                    ║
║  Règles injectées à chaque prompt : .claude/rules/CRITICAL.md      ║
║  L'IA propose, l'humain dispose.                                   ║
╚═══════════════════════════════════════════════════════════════════╝

BANNER

# Warn sur branche protégée
if command -v git >/dev/null 2>&1; then
  branch=$(git rev-parse --abbrev-ref HEAD 2>/dev/null || echo "")
  case "$branch" in
    main|master|production|staging|infra-prod|infra-staging)
      echo "::warning::Branche protégée '$branch' — toute modification est Tier 1 humain." >&2
      ;;
  esac
fi

# Check binaires essentiels
for bin in git; do
  if ! command -v "$bin" >/dev/null 2>&1; then
    echo "::error::Binaire manquant : $bin" >&2
  fi
done

# Check binaires recommandés
missing=()
for bin in gh jq cargo rustup gitleaks shfmt; do
  if ! command -v "$bin" >/dev/null 2>&1; then
    missing+=("$bin")
  fi
done

if [ "${#missing[@]}" -gt 0 ]; then
  echo "::warning::Binaires optionnels manquants : ${missing[*]}" >&2
fi

exit 0
