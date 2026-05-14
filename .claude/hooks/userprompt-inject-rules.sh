#!/usr/bin/env bash
# LE HOOK MAGIQUE — prepend CRITICAL.md à chaque user prompt.
# Sans ça, la mémoire de l'agent dérive après 20-30 tours.

set -euo pipefail

rules_file=".claude/rules/CRITICAL.md"

if [ -f "$rules_file" ]; then
  printf '\n<system-injected from=".claude/rules/CRITICAL.md">\n'
  cat "$rules_file"
  printf '\n</system-injected>\n'
fi
