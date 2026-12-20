#!/usr/bin/env bash
# Autotest des règles du plancher ajoutées pour la lettre de mission, point 5 (appelé par
# harness/autotest.sh ; aussi la sélection `script:` des mutants R-plancher-*). Sans réseau :
#   images      le juge sur des rapports Trivy figés : témoin vert, haute ou critique corrigeable →
#               rouge, exception de l'image → vert ; exception d'une autre image ou d'un autre
#               binaire, sans image, échue, sans raison, sans échéance, plus de 30 jours après le
#               constat, critique couverte au-delà de 7 jours → rouge ; rapport absent ou vide →
#               rouge ; image sans composant reconnu → signalée, ni saine ni rouge ;
#   migrations  aucune → vert à vide ; montée sans descente, .sql sans suffixe, image absente du poste
#               (jamais tirée) → rouge ; rejeu sur base jetable : paire
#               juste → vert, descente incomplète → rouge (Docker, image déjà présente, jamais tirée).
set -uo pipefail
H="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
# Verrou propre : ce script tourne aussi sous le verrou commun (gate harnais, gate mutants).
export KZ_VERROU="$T/verrou.lock"
echec=0
ok() { echo "  ✓ $1"; }
ko() { echo "  ✗ $1"; echec=1; }

# --- images : le juge sur des rapports figés ---
J=(python3 "$H/juge-images.py" --rapports "$T/rap" --images "$T/images.txt" --exceptions "$T/ex.yaml" --aujourdhui 2026-12-12)
rapport() {  # rapport <gravité> <version corrigée ou vide> : une image, une faille CVE-0000-0001
  mkdir -p "$T/rap"; printf 'img:1\ta.json\n' > "$T/images.txt"
  cat > "$T/rap/a.json" <<JSON
{"ArtifactName": "img:1", "Metadata": {"ImageID": "sha256:0"}, "Results": [{"Target": "img:1", "Vulnerabilities": [
  {"VulnerabilityID": "CVE-0000-0001", "PkgName": "libx", "InstalledVersion": "1.0", "FixedVersion": "$2", "Severity": "$1"},
  {"VulnerabilityID": "CVE-0000-0002", "PkgName": "liby", "InstalledVersion": "1.0", "FixedVersion": "1.1", "Severity": "MEDIUM"}]}]}
JSON
}
exception() { printf 'vulnerabilities:\n  - id: CVE-0000-0001\n%s' "$1" > "$T/ex.yaml"; }
juge() {  # juge <libellé> <code attendu> [<motif attendu dans la sortie>]
  local s c; s="$("${J[@]}" 2>&1)"; c=$?
  if [ "$c" -eq "$2" ] && grep -q -- "${3:-}" <<<"$s"; then ok "images : $1 (code $c)"
  else ko "images : $1 : code $c, attendu $2${3:+ et « $3 »} : $(tail -2 <<<"$s")"; fi
}
V=$'    images: ["img:1"]\n    statement: chemin de correction vérifié\n    constate_le: 2026-12-12\n'
: > "$T/ex.yaml"
rapport HIGH "";        juge "haute sans correctif, moyenne corrigeable → vert (témoin)" 0
rapport HIGH "1.1";     juge "haute corrigeable → rouge" 1 "CVE-0000-0001 HIGH"
rapport CRITICAL "1.1"; juge "critique corrigeable → rouge" 1 "CVE-0000-0001 CRITICAL"
rapport HIGH "1.1"
exception "$V"$'    expired_at: 2026-12-22\n'
juge "haute couverte par une exception datée de son image → vert" 0
exception "${V/img:1/img:2}"$'    expired_at: 2026-12-22\n'
juge "exception d'une autre image → rouge" 1 "CVE-0000-0001 HIGH"
exception "$V"$'    paths: ["usr/bin/autre"]\n    expired_at: 2026-12-22\n'
juge "exception d'un autre binaire de l'image → rouge" 1 "CVE-0000-0001 HIGH"
exception "${V/    images: \[\"img:1\"\]$'\n'/}"$'    expired_at: 2026-12-22\n'
juge "exception sans image → rouge" 1 "sans `images`"
exception "${V/constate_le: 2026-12-12/constate_le: 2026-11-20}"$'    expired_at: 2026-12-11\n'
juge "exception échue → rouge" 1 "échue le"
exception "${V/statement: chemin de correction vérifié/statement: \"\"}"$'    expired_at: 2026-12-22\n'
juge "exception sans raison → rouge" 1 "sans raison"
exception "$V"
juge "exception sans échéance → rouge" 1 "sans échéance"
exception "${V/constate_le: 2026-12-12/constate_le: 2026-11-01}"$'    expired_at: 2026-12-20\n'
juge "échéance au-delà de 30 jours après le constat → rouge" 1 "au-delà de 30 jours"
rapport CRITICAL "1.1"
exception "$V"$'    expired_at: 2026-12-30\n'
juge "critique couverte au-delà de 7 jours → rouge" 1 "au-delà de 7 jours"
exception "$V"$'    expired_at: 2026-12-20\n'
juge "critique couverte 8 jours sans arbitrage → rouge" 1 "au-delà de 7 jours"
exception "$V"$'    arbitrage: "PO, 2026-12-17, prolonge"\n    expired_at: 2026-12-26\n'
juge "critique prolongée par arbitrage, 14 jours → vert" 0
exception "$V"$'    arbitrage: "PO, 2026-12-17, prolonge"\n    expired_at: 2026-12-27\n'
juge "critique prolongée par arbitrage au-delà de 14 jours → rouge" 1 "au-delà de 14 jours"
exception "$V"$'    arbitrage: ""\n    expired_at: 2026-12-20\n'
juge "arbitrage vide → sans effet, rouge" 1 "au-delà de 7 jours"
: > "$T/ex.yaml"; rapport HIGH ""; rm "$T/rap/a.json"
juge "rapport absent → rouge" 1 "absent ou illisible"
echo '{}' > "$T/rap/a.json"
juge "rapport vide → rouge" 1 "rapport vide"
echo '{"ArtifactName": "img:1", "Metadata": {"ImageID": "sha256:0"}}' > "$T/rap/a.json"
s="$("${J[@]}" 2>&1)"; c=$?
if [ "$c" -eq 0 ] && grep -q "rien d'analysable" <<<"$s" && ! grep -q "1 image(s) sans faille" <<<"$s"; then
  ok "images : image sans composant reconnu → signalée, ni saine ni rouge"; else ko "images : image sans composant mal dite (code $c)"; fi

# --- migrations ---
M="$T/m"; rm -rf "$M"; mkdir -p "$M/harness" "$M/deploiement"
cp "$H/commun.sh" "$H/plancher-migrations.sh" "$M/harness/"
[ -f "$H/../deploiement/versions.env" ] && cp "$H/../deploiement/versions.env" "$M/deploiement/"
mig() { KZ_RACINE="$M" bash "$M/harness/plancher-migrations.sh" 2>&1; }
s="$(mig)"; c=$?
if [ "$c" -eq 0 ] && grep -q "aucune" <<<"$s"; then ok "migrations : aucune → vert à vide"; else ko "migrations : dépôt sans migration (code $c)"; fi
mkdir -p "$M/crates/x/migrations"
printf 'CREATE TABLE IF NOT EXISTS a (id INT);\nCREATE TABLE IF NOT EXISTS b (id INT);\n' > "$M/crates/x/migrations/0001_t.up.sql"
s="$(mig)"; c=$?
if [ "$c" -ne 0 ] && grep -q "sans descente" <<<"$s"; then ok "migrations : montée sans descente → rouge"; else ko "migrations : montée sans descente non vue (code $c)"; fi
printf 'SELECT 1;\n' > "$M/crates/x/migrations/0002_sans_sens.sql"; printf 'SELECT 1;\n' > "$M/crates/x/migrations/0001_t.down.sql"
s="$(mig)"; c=$?
if [ "$c" -ne 0 ] && grep -q "sens inconnu" <<<"$s"; then ok "migrations : .sql sans suffixe → rouge"; else ko "migrations : .sql sans suffixe non vu (code $c)"; fi
rm "$M/crates/x/migrations/0002_sans_sens.sql"
# Image absente du poste : rouge, jamais tirée (base dérivée locale, décision du PO du 2026-12-20).
s="$(KZ_PG_IMAGE=kongruenz/plancher-pg:absente-autotest mig)"; c=$?
if [ "$c" -ne 0 ] && grep -q "absente du poste" <<<"$s"; then ok "migrations : image absente du poste → rouge, sans tirage"; else ko "migrations : image absente non vue (code $c)"; fi
rm "$M/crates/x/migrations/0001_t.down.sql"
img="$(sed -n 's/^PLANCHER_PG_IMAGE=//p' "$M/deploiement/versions.env" 2>/dev/null)"
if [ -z "$img" ] || ! docker image inspect "$img" >/dev/null 2>&1; then
  ko "migrations : image PostgreSQL du plancher absente du poste (${img:-non épinglée}) ; bash harness/run-plancher.sh la construit, l'autotest ne tire rien"
else
  printf 'DROP TABLE b;\nDROP TABLE a;\n' > "$M/crates/x/migrations/0001_t.down.sql"
  s="$(mig)"; c=$?
  if [ "$c" -eq 0 ] && grep -q "1 rejouée" <<<"$s"; then ok "migrations : paire juste → vert"; else ko "migrations : paire juste refusée (code $c) $s"; fi
  printf 'DROP TABLE b;\n' > "$M/crates/x/migrations/0001_t.down.sql"
  s="$(mig)"; c=$?
  if [ "$c" -ne 0 ] && grep -q "ne rend pas le schéma" <<<"$s"; then ok "migrations : descente incomplète → rouge"; else ko "migrations : descente incomplète non vue (code $c)"; fi
fi

[ "$echec" -eq 0 ] && echo "plancher (autotest): 🟢 les règles conteneurs et migrations savent rougir." \
  || echo "plancher (autotest): 🔴 une règle passe au vert à tort."
exit "$echec"
