#!/usr/bin/env bash
# Gate `harnais`, partie courte : la règle V5 du gate `verify` borne le binaire de la tranche à ses
# crates nommés (story 0.3, story 2.3 ; story L.3, décision du PO du 2026-12-14 : les trois crates
# du déploiement consenti). Séparé de harness/autotest.sh pour qu'un mutant de cette règle se joue
# sous le délai d'un mutant (M-R-L3-2-1). Sur un mini-dépôt jetable, hors ligne :
#   un crate hors module lié au binaire → rouge « V5 » ;
#   l'adaptateur HTTP de l'associé passe, un autre crate « associe-* » rougit ;
#   deploiement-domain, -application et -http passent, un autre crate « deploiement-* » rougit.
set -uo pipefail
H="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
echec=0
ok() { echo "  ✓ $1"; }
ko() { echo "  ✗ $1"; echec=1; }
source "$H/mini-depot.sh"

# crates <nom…> : crates vides du mini-dépôt, membres du workspace avec le binaire.
crates() {
  local c membres='"mini-domain"'
  for c in kongruenz-monolith "$@"; do
    mkdir -p "$T/d/$c/src"; echo "//! Crate de l'autotest." > "$T/d/$c/src/lib.rs"
    printf '[package]\nname = "%s"\nversion = "0.1.0"\nedition = "2024"\nlicense = "AGPL-3.0-or-later"\npublish = false\n' "$c" > "$T/d/$c/Cargo.toml"
    membres="$membres, \"$c\""
  done
  printf '[dependencies]\n' >> "$T/d/kongruenz-monolith/Cargo.toml"
  sed -i "s/members = \[\"mini-domain\"\]/members = [$membres]/" "$T/d/Cargo.toml"
}
# lier <crate> : le binaire de la tranche dépend de <crate>.
lier() { printf '%s = { path = "../%s" }\n' "$1" "$1" >> "$T/d/kongruenz-monolith/Cargo.toml"; }
verify() { KZ_RACINE="$T/d" bash "$T/d/harness/verify.sh" 2>&1; }

# --- un autre module ---
mini; crates intrus-domain; lier intrus-domain
s="$(verify)"; c=$?
if [ "$c" -ne 0 ] && grep -q "V5" <<<"$s"; then ok "verify : tranche qui lie un autre module → rouge « V5 »"; else ko "verify : tranche non bornée (code $c) $s"; fi

# --- story 2.3 : V5 nomme ses crates ; le préfixe « associe- » ne suffit pas ---
mini; crates associe-http associe-intrus; lier associe-http
s="$(verify)"; c=$?
if ! grep -q "V5" <<<"$s"; then ok "verify : tranche qui lie l'adaptateur HTTP de l'associé → pas de « V5 »"; else ko "verify : adaptateur HTTP refusé par V5 (code $c) $s"; fi
lier associe-intrus
s="$(verify)"; c=$?
if [ "$c" -ne 0 ] && grep -q "V5 le binaire de la tranche lie associe-intrus" <<<"$s"; then ok "verify : tranche qui lie un autre crate associe-* → rouge « V5 »"; else ko "verify : associe-intrus non vu (code $c) $s"; fi

# --- story L.3 : les trois crates nommés du déploiement, rien d'autre ---
mini; crates deploiement-domain deploiement-application deploiement-http deploiement-intrus
lier deploiement-domain; lier deploiement-application; lier deploiement-http
s="$(verify)"; c=$?
if ! grep -q "V5" <<<"$s"; then ok "verify : tranche qui lie deploiement-domain, -application et -http → pas de « V5 »"; else ko "verify : crates du déploiement refusés par V5 (code $c) $s"; fi
lier deploiement-intrus
s="$(verify)"; c=$?
if [ "$c" -ne 0 ] && grep -q "V5 le binaire de la tranche lie deploiement-intrus" <<<"$s"; then ok "verify : tranche qui lie un autre crate deploiement-* → rouge « V5 »"; else ko "verify : deploiement-intrus non vu (code $c) $s"; fi
exit "$echec"
