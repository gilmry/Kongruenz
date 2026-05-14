#!/usr/bin/env bash
# Garde-fou hexagonal — refuse l'import d'infrastructure dans le domain.
# Listé dans KoproGo AGENT_GUARDRAILS.md comme "à matérialiser" ; Kongruenz
# le matérialise dès J1.

set -euo pipefail

event=$(cat)
path=$(echo "$event" | jq -r '.tool_input.path // .tool_input.file_path // ""')
content=$(echo "$event" | jq -r '.tool_input.content // ""')

# On audite uniquement les fichiers du domain de chaque module.
case "$path" in
  *modules/*/koprogo-domain/src/*.rs|*modules/*/banko-domain/src/*.rs|*modules/*/gestudio-domain/src/*.rs|*modules/*/taginy-domain/src/*.rs|*modules/*/digital-flows-domain/src/*.rs)
    if [ -n "$content" ]; then
      offenders=$(printf '%s' "$content" | grep -nE "^use (sqlx|actix|tokio::net|tokio::fs|tokio::io|reqwest|tauri|axum|sea_orm|diesel)" || true)
      if [ -n "$offenders" ]; then
        echo "::error::Violation hexagonale dans $path :" >&2
        printf '%s\n' "$offenders" >&2
        echo "::error::Le domain ne dépend d'AUCUN crate d'infrastructure. Migre l'usage dans <module>-infrastructure/." >&2
        exit 2
      fi
    fi
    ;;
esac

exit 0
