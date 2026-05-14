#!/usr/bin/env bash
# Warn (non bloquant) sur les anti-patterns Maury récents.
# - Rust : .unwrap() / .expect() / Result<_, String> hors tests
# - TypeScript / Svelte : : any / as any

set -euo pipefail

event=$(cat)
path=$(echo "$event" | jq -r '.tool_input.path // .tool_input.file_path // ""')

# Rust
case "$path" in
  *.rs)
    case "$path" in
      *test*.rs|*tests/*|*/tests/*|*_test.rs|*tests.rs|*/bench/*|*/benches/*)
        # Tests autorisés à utiliser unwrap/expect
        ;;
      *)
        if [ -f "$path" ]; then
          if grep -nE "\.unwrap\(\)|\.expect\(" "$path" >/dev/null 2>&1; then
            echo "::warning file=$path::Anti-pattern Maury : .unwrap()/.expect() détecté en code de prod" >&2
          fi
          if grep -nE "Result<[^,>]+, *String>" "$path" >/dev/null 2>&1; then
            echo "::warning file=$path::Anti-pattern Maury : Result<_, String> détecté (utiliser un type d'erreur typé)" >&2
          fi
          if grep -nE "(\.0|\.0f64)\b.* *as +f32|: *f64\b|: *f32\b" "$path" >/dev/null 2>&1; then
            case "$path" in
              *iot*|*sensor*|*physical*)
                # IoT autorisé à utiliser f64 (ADR-002 Kongruenz)
                ;;
              *)
                echo "::warning file=$path::Anti-pattern Maury : f32/f64 détecté hors IoT (utiliser rust_decimal::Decimal)" >&2
                ;;
            esac
          fi
        fi
        ;;
    esac
    ;;
esac

# TypeScript / Svelte
case "$path" in
  *.ts|*.tsx|*.svelte)
    case "$path" in
      *test*.ts|*tests/*|*/tests/*|*.spec.ts|*.test.ts)
        ;;
      *)
        if [ -f "$path" ]; then
          if grep -nE ": *any\b|as +any\b" "$path" >/dev/null 2>&1; then
            echo "::warning file=$path::Anti-pattern Maury : type any détecté en code de prod" >&2
          fi
          if grep -n "localStorage" "$path" >/dev/null 2>&1; then
            if grep -nE "localStorage.*(token|jwt|secret|password|key)" "$path" >/dev/null 2>&1; then
              echo "::warning file=$path::Anti-pattern Maury : token/secret en localStorage (utiliser httpOnly cookie ou Web Crypto)" >&2
            fi
          fi
        fi
        ;;
    esac
    ;;
esac

exit 0
