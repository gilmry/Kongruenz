#!/usr/bin/env bash
# Avant que l'agent termine son tour, scan gitleaks (staged + worktree).
# Si fuite détectée → exit 2 → l'agent ne peut PAS terminer.

set -euo pipefail

if command -v gitleaks >/dev/null 2>&1; then
  if ! gitleaks protect --staged --no-banner --redact 2>&1; then
    echo "::error::Secret détecté dans les fichiers staged. Annule via 'git restore --staged'." >&2
    exit 2
  fi
  if ! gitleaks protect --no-banner --redact 2>&1; then
    echo "::error::Secret détecté dans le working-tree. Nettoie avant de continuer." >&2
    exit 2
  fi
else
  # Fallback grep si gitleaks absent
  if git -C "$(pwd)" diff --staged 2>/dev/null | grep -E "AKIA[0-9A-Z]{16}|gh[ops]_[A-Za-z0-9]{36,}|-----BEGIN [A-Z ]*PRIVATE KEY-----" >/dev/null 2>&1; then
    echo "::error::Secret détecté en staged (gitleaks indisponible, fallback grep)." >&2
    exit 2
  fi
fi

exit 0
