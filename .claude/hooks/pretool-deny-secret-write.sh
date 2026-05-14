#!/usr/bin/env bash
# Bloque l'écriture de secrets : path-based ET content-based.
# Exit 2 = refus définitif (l'agent ne peut pas réessayer).

set -euo pipefail

event=$(cat)

path=$(echo "$event" | jq -r '.tool_input.path // .tool_input.file_path // ""')
content=$(echo "$event" | jq -r '.tool_input.content // ""')

# Path-based deny
case "$path" in
  */.env|*/.env.*|*/*.pem|*/age.key|*/*.age.key|*/*.gpg|*/secrets/*|*/credentials*)
    # Allowlist : templates et exemples ne sont pas des secrets
    case "$path" in
      *.example|*.example.*|*.tpl|*.j2|*/.env.example|*/.env.template)
        exit 0
        ;;
    esac
    echo "::error::Refusé : écriture sur chemin sensible '$path'. Use SOPS + age pour les secrets." >&2
    exit 2
    ;;
esac

# Content-based deny : regex pour secrets connus
if [ -n "$content" ]; then
  if printf '%s' "$content" | grep -E "AKIA[0-9A-Z]{16}|ASIA[0-9A-Z]{16}" >/dev/null 2>&1; then
    echo "::error::Refusé : AWS Access Key ID détectée dans le contenu." >&2
    exit 2
  fi
  if printf '%s' "$content" | grep -E "gh[ops]_[A-Za-z0-9]{36,}" >/dev/null 2>&1; then
    echo "::error::Refusé : GitHub token détecté dans le contenu." >&2
    exit 2
  fi
  if printf '%s' "$content" | grep -E "xox[baprs]-[A-Za-z0-9-]{10,}" >/dev/null 2>&1; then
    echo "::error::Refusé : Slack token détecté dans le contenu." >&2
    exit 2
  fi
  if printf '%s' "$content" | grep -E "-----BEGIN [A-Z ]*PRIVATE KEY-----" >/dev/null 2>&1; then
    echo "::error::Refusé : clé privée détectée dans le contenu." >&2
    exit 2
  fi
fi

exit 0
