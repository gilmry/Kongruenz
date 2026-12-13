#!/usr/bin/env bash
# Autotest de la recherche de secrets et de données personnelles dans les journaux (story 4.7,
# FR-034, DoD 8 ; harness/journaux-propres.py), sans grappe : de faux journaux, de fausses valeurs.
# Témoin propre → vert ; une valeur cherchée, un jeton JWT inconnu, une adresse avec mot de passe →
# rouge, et la valeur n'apparaît jamais dans la sortie ; aucun journal ou aucune valeur → rouge
# « preuve vide ». Appelé par harness/autotest.sh ; aussi la sélection `script:` des mutants
# M-FR-034-1 à 3.
set -uo pipefail
H="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
echec=0
ok() { echo "  ✓ $1"; }
ko() { echo "  ✗ $1"; echec=1; }

secret="valeur-fictive-$(od -An -N8 -tx1 /dev/urandom | tr -d ' \n')"
printf 'confiance/essai:password\t%s\nroyaume:personne:email\tpersonne-fictive-9@exemple.invalid\n' "$secret" > "$T/aiguilles"
mkdir -p "$T/propre" "$T/valeur" "$T/jwt" "$T/uri" "$T/vide"
printf 'démarrage\nconnexion à la base établie\n' > "$T/propre/os.log"
cp "$T/propre/os.log" "$T/valeur/os.log"; printf 'erreur : %s refusé\n' "$secret" >> "$T/valeur/os.log"
cp "$T/propre/os.log" "$T/jwt/os.log"
# Fabriqués à l'exécution : écrits en clair, ils feraient rougir Gitleaks (gate `plancher`).
b64() { printf '%s' "$1" | base64 -w0 | tr '+/' '-_' | tr -d '='; }
printf 'Authorization: Bearer %s.%s.%s\n' "$(b64 '{"alg":"RS256"}')" "$(b64 '{"sub":"fictif"}')" "$(b64 signature)" >> "$T/jwt/os.log"
mdp="motdepasse""fictif"
cp "$T/propre/os.log" "$T/uri/os.log"; printf 'base : postgresql://%s:%s@os-pg:5432/k\n' kongruenz_app "$mdp" >> "$T/uri/os.log"

juger() {  # <dossier> <fichier d'aiguilles> : code de sortie, sortie dans $T/sortie
  KZ_AIGUILLES="$2" python3 "$H/journaux-propres.py" "$1" > "$T/sortie" 2>&1
}

juger "$T/propre" "$T/aiguilles"; c=$?
[ "$c" = 0 ] && ok "journaux : témoin propre → vert" || ko "journaux : témoin propre rouge (code $c)"
juger "$T/valeur" "$T/aiguilles"; c=$?
if [ "$c" = 1 ] && grep -q "confiance/essai:password" "$T/sortie" && ! grep -qF "$secret" "$T/sortie"; then
  ok "journaux : valeur d'un Secret dans un journal → rouge, valeur jamais affichée"
else ko "journaux : valeur d'un Secret non vue, ou affichée (code $c)"; fi
juger "$T/jwt" "$T/aiguilles"; c=$?
[ "$c" = 1 ] && grep -q "jeton JWT" "$T/sortie" && ok "journaux : jeton JWT inconnu → rouge" || ko "journaux : jeton JWT non vu (code $c)"
juger "$T/uri" "$T/aiguilles"; c=$?
if [ "$c" = 1 ] && grep -q "adresse avec mot de passe" "$T/sortie" && ! grep -qF "$mdp" "$T/sortie"; then
  ok "journaux : adresse avec mot de passe → rouge, mot de passe jamais affiché"
else ko "journaux : adresse avec mot de passe non vue, ou affichée (code $c)"; fi
juger "$T/vide" "$T/aiguilles"; c=$?
[ "$c" = 2 ] && ok "journaux : aucun journal relevé → rouge « preuve vide »" || ko "journaux : aucun journal accepté (code $c)"
: > "$T/aucune"
juger "$T/propre" "$T/aucune"; c=$?
[ "$c" = 2 ] && ok "journaux : aucune valeur cherchée → rouge « preuve vide »" || ko "journaux : aucune valeur acceptée (code $c)"

[ "$echec" = 0 ] && echo "autotest journaux : 🟢 la recherche sait rougir" || echo "autotest journaux : 🔴"
exit "$echec"
