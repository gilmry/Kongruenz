#!/usr/bin/env bash
# Gate `harnais`, partie courte : la clé `protege` du catalogue des mutants (harness/mutants.py,
# motif PROTEGE) admet les identifiants du PRD de l'OS d'entité, FR-E<nn> et NFR-E<nn> (story E0.1,
# décision du PO du 2026-12-20, C-1), et rien d'autre de plus. Séparé de harness/autotest.sh pour
# qu'un mutant de ce motif se joue sous le délai d'un mutant (M-R-mutants-protege-1). Joué dans la
# copie du gate `mutants`, il prend le mutants.py de cette copie (H). Sur un mini-dépôt jetable,
# hors ligne :
#   @happy    protege = "FR-E01", puis "NFR-E05" : catalogue lu, mutant joué et tué (code 0) ;
#   @edge     "FR-E40" et "NFR-E13" (bornes hautes du PRD) admis ; "FR-001" (forme de la tranche)
#             toujours admis ;
#   @negative "FR-E1", "NFR-E5", "NFR-05", "FR-EX01" : catalogue mal formé (code 4), un cas chacun ;
#   @security les voisins d'un motif trop large (trois chiffres, suffixe, préfixe, lettres, forme
#             étrangère, saut de ligne final) : code 4, un cas chacun ;
#   @security le message d'erreur nomme les deux formes ajoutées (le gate garde son pouvoir de
#             rougir, et dit pourquoi) ;
#   TE-E01    une exigence bien formée qu'aucun document (docs/**/*.md) ne nomme, ou nommée
#             seulement comme morceau d'une autre : code 4 ; une règle R-… n'est pas cherchée. Les
#             cas de forme se jugent sur leur propre message : l'absence ne les masque pas.
set -uo pipefail
H="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
echec=0
ok() { echo "  ✓ $1"; }
ko() { echo "  ✗ $1"; echec=1; }
source "$H/mini-depot.sh"
export CARGO_TARGET_DIR="$T/cible"

mini
mkdir -p "$T/d/docs/conception"
printf '%s\n' FR-E01 NFR-E05 FR-E40 NFR-E13 FR-001 SEC-0011 ADR-0222 > "$T/d/docs/conception/exigences.md"
# jouer <protege> : un mutant tué du mini-dépôt, sous cet identifiant ; rend la sortie, code du gate.
jouer() {
  printf '[[mutant]]\nid = "M-age-1"\nprotege = "%s"\nfichier = "mini-domain/src/lib.rs"\navant = "age >= 18"\napres = "age >= 17"\ntests = ["mini-domain"]\n' \
    "$1" > "$T/d/tests/mutants/catalogue.toml"
  python3 "$H/mutants.py" --racine "$T/d" --travail "$T/travail" --rapport rapports-mutants 2>&1
}

for p in FR-E01 NFR-E05 FR-E40 NFR-E13 FR-001; do
  s="$(jouer "$p")"; c=$?
  if [ "$c" -eq 0 ] && grep -q "1 tués" <<<"$s"; then ok "mutants : protege = \"$p\" admis, mutant joué et tué (code 0)"
  else ko "mutants : protege = \"$p\" refusé ou non joué (code $c) $s"; fi
done

# Un motif élargi de trop se voit à ses voisins : trois chiffres, suffixe, préfixe, lettres, forme
# étrangère, saut de ligne final (que « $ » laisse passer hors fullmatch ; \n s'écrit en TOML).
for p in FR-E1 NFR-E5 NFR-05 FR-EX01 FR-E001 NFR-E005 FR-E01x NFR-E05-a xFR-E01 NFR-EX01 XX-E01 'FR-E01\n'; do
  s="$(jouer "$p")"; c=$?
  if [ "$c" -eq 4 ] && grep -qF "nomme SEC-xxx, R-" <<<"$s"; then ok "mutants : protege = \"$p\" → catalogue mal formé (code 4)"
  else ko "mutants : protege = \"$p\" admis à tort (code $c, attendu 4) $s"; fi
done

s="$(jouer FR-EX01)"
if grep -qF "FR-…, FR-E<nn>, NFR-E<nn>," <<<"$s"; then ok "mutants : le message de \`protege\` nomme FR-E<nn> et NFR-E<nn>"
else ko "mutants : le message de \`protege\` ne nomme pas les deux formes ajoutées : $s"; fi

# TE-E01 : l'exigence doit exister, pas seulement en avoir la forme. FR-E05 ne se lit pas dans
# NFR-E05, que le document nomme ; SEC-001 ni ADR-022 dans SEC-0011 et ADR-0222.
for p in FR-E05 FR-E39 NFR-E99 FR-999 SEC-999 SEC-001 ADR-999 ADR-022; do
  s="$(jouer "$p")"; c=$?
  if [ "$c" -eq 4 ] && grep -qF "nomme $p, absente de docs/" <<<"$s"; then ok "mutants : protege = \"$p\", dans aucun document → code 4"
  else ko "mutants : protege = \"$p\" admis sans document (code $c, attendu 4) $s"; fi
done
s="$(jouer R-regle-du-catalogue)"; c=$?
if [ "$c" -eq 0 ]; then ok "mutants : une règle R-… ne se cherche pas dans les documents (code 0)"
else ko "mutants : règle R-… refusée (code $c) $s"; fi
exit "$echec"
