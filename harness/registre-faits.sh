#!/usr/bin/env bash
# Registre de faits du cockpit (story 3.1 ; décision A9 du PO, proposition 3.2) : lit
# GET /v1/faits et écrit <répertoire>/registre-faits.json, exactement un `PageFaits` du contrat
# (docs/contrat/schemas/PageFaits.1.json), par écriture atomique (fichier temporaire dans le même
# répertoire, puis renommage). Un échec (service injoignable, statut ≠ 200, corps hors forme)
# laisse l'ancien fichier intact et sort ≠ 0.
#
# Usage : bash harness/registre-faits.sh <répertoire> [limite]
#   KZ_URL                    base du service (défaut : http://localhost:8080) ;
#   KZ_JETON_LECTURE          jeton de lecture, lu dans l'environnement, ou
#   KZ_JETON_LECTURE_FICHIER  chemin d'un fichier qui le contient.
# Le jeton n'est jamais pris en argument, jamais affiché, jamais écrit : il passe à curl par son
# entrée standard (configuration), pas par sa ligne de commande.
set -euo pipefail
rouge() { echo "registre-faits: 🔴 $*" >&2; exit 1; }

dest="${1:-}"
limite="${2:-200}"
[ -n "$dest" ] && [ -d "$dest" ] || rouge "usage : registre-faits.sh <répertoire existant> [limite]"
case "$limite" in ''|*[!0-9]*) rouge "limite hors forme (1 à 200)." ;; esac
[ "$limite" -ge 1 ] && [ "$limite" -le 200 ] || rouge "limite hors borne (1 à 200)."
url="${KZ_URL:-http://localhost:8080}"

jeton="${KZ_JETON_LECTURE:-}"
if [ -z "$jeton" ] && [ -n "${KZ_JETON_LECTURE_FICHIER:-}" ]; then
  jeton="$(tr -d '\r\n' < "$KZ_JETON_LECTURE_FICHIER")"
fi
[ -n "$jeton" ] || rouge "aucun jeton de lecture (KZ_JETON_LECTURE ou KZ_JETON_LECTURE_FICHIER)."
case "$jeton" in *[!A-Za-z0-9._~+/=-]*) rouge "jeton hors forme." ;; esac

tmp="$(mktemp "$dest/.registre-faits.XXXXXX")"
trap 'rm -f "$tmp"' EXIT

statut="$(printf 'header = "Authorization: Bearer %s"\n' "$jeton" \
  | curl --silent --show-error --max-time 10 --config - \
      --output "$tmp" --write-out '%{http_code}' "$url/v1/faits?limite=$limite" 2>/dev/null)" \
  || rouge "service injoignable ($url)."
[ "$statut" = 200 ] || rouge "statut $statut reçu, 200 attendu ; ancien registre gardé."

# Forme fermée d'un PageFaits, contrôlée avant le renommage (le test de la story 3.1 la juge
# aussi contre le schéma). Aucun champ en plus, aucun en moins.
python3 -I - "$tmp" <<'PY' || rouge "corps hors forme ; ancien registre gardé."
import json, re, sys
p = json.load(open(sys.argv[1], encoding="utf-8"))
assert isinstance(p, dict) and {"faits", "chaine"} <= set(p) <= {"faits", "suivant", "chaine"}
assert isinstance(p["faits"], list) and len(p["faits"]) <= 200
assert "suivant" not in p or (isinstance(p["suivant"], int) and not isinstance(p["suivant"], bool))
c = p["chaine"]
assert isinstance(c, dict) and set(c) == {"derniere_verification", "resultat"}
assert c["resultat"] in ("intacte", "rompue")
date = re.compile(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?(Z|[+-]\d{2}:\d{2})$")
assert isinstance(c["derniere_verification"], str) and date.match(c["derniere_verification"])
cles = {"sequence", "type", "vocabulaire", "survenu_le", "flux_type", "flux_id", "version", "role", "etat"}
etats = {"ouverte", "consentie", "objectee", "conflit_en_attente_de_decision", "conflit_escalade"}
for f in p["faits"]:
    assert isinstance(f, dict) and set(f) == cles
    assert f["role"] == "associe" and f["etat"] in etats
    assert f["flux_type"] in ("associe.rfc", "associe.conflit")
PY

chmod 0644 "$tmp"
mv -f "$tmp" "$dest/registre-faits.json"
trap - EXIT
echo "registre-faits: 🟢 $dest/registre-faits.json écrit."
