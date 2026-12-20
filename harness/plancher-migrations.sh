#!/usr/bin/env bash
# Plancher « migrations réversibles » (lettre de mission, point 5), appelé par run-plancher.sh.
#   statique  chaque `migrations/NNNN_nom.up.sql` du dépôt a sa `.down.sql`, et l'inverse ; un
#             `.sql` de migrations sans l'un de ces suffixes rougit (son sens est inconnu) ;
#   rejeu     par dossier de migrations, sur une base PostgreSQL jetable (conteneur kz-plancher-*,
#             sans port publié, détruit en sortie), migration par migration dans l'ordre :
#             montée, descente, montée. Le schéma (pg_dump --schema-only, privilèges compris) après
#             la descente doit égaler celui d'avant la montée, et la seconde montée celui de la
#             première. Témoin d'abord : deux dumps d'une base inchangée doivent être identiques.
# Sans migration au dépôt, la règle passe à vide et le dit. Le rejeu attend le verrou commun.
# harness/migrations-prealable.sql, s'il existe, est joué une fois avant (ex. rôles du cluster,
# qu'un pg_dump de base ne voit pas). Image : PLANCHER_PG_IMAGE de deploiement/versions.env, la base
# dérivée sans gosu que construit harness/image-plancher-pg.sh, jamais tirée (KZ_PG_IMAGE la
# remplace). Codes : 0 vert ; 1 rouge.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
rouge() { echo "migrations: 🔴 $*"; exit 1; }

mapfile -t ups < <(cd "$KZ_RACINE" && find . \( -path ./target -o -path ./.git -o -path ./harness/rapports \) -prune \
  -o -type f -path '*/migrations/*' -name '*.sql' -print | sed 's|^\./||' | sort)
[ "${#ups[@]}" -gt 0 ] || { echo "  ✓ migrations : aucune au dépôt, rien à rejouer"; exit 0; }
# Sous le verrou commun, priorité basse (ne pas envelopper ce script dans `lourd`).
if [ -z "${KZ_MIGRATIONS_VERROUILLE:-}" ]; then
  export KZ_MIGRATIONS_VERROUILLE=1; mkdir -p "$(dirname "$KZ_VERROU")"
  verrouille nice -n 19 bash "${BASH_SOURCE[0]}" "$@"; exit $?
fi

manque=0
for f in "${ups[@]}"; do
  case "$f" in
    *.up.sql)   [ -f "$KZ_RACINE/${f%.up.sql}.down.sql" ] || { echo "  ✗ $f : sans descente (.down.sql)"; manque=1; } ;;
    *.down.sql) [ -f "$KZ_RACINE/${f%.down.sql}.up.sql" ] || { echo "  ✗ $f : descente sans montée (.up.sql)"; manque=1; } ;;
    *)          echo "  ✗ $f : ni .up.sql ni .down.sql, sens inconnu"; manque=1 ;;
  esac
done
[ "$manque" -eq 0 ] || rouge "une migration n'a pas sa paire montée/descente."
echo "  ✓ migrations : chaque montée a sa descente"

if [ -z "${KZ_PG_IMAGE:-}" ] && [ -f "$KZ_RACINE/deploiement/versions.env" ]; then
  KZ_PG_IMAGE="$(sed -n 's/^PLANCHER_PG_IMAGE=//p' "$KZ_RACINE/deploiement/versions.env")"
fi
[ -n "${KZ_PG_IMAGE:-}" ] || rouge "aucune image PostgreSQL (PLANCHER_PG_IMAGE de deploiement/versions.env)."
command -v docker >/dev/null || rouge "docker absent."

PG="kz-plancher-pg-$$"
trap 'docker rm -f "$PG" >/dev/null 2>&1' EXIT
# --user postgres : l'entrée de l'image n'appelle gosu que sous root ; l'image du plancher n'a plus de
# gosu (décision du PO du 2026-12-20, harness/image-plancher-pg.sh). --pull never : une image absente du
# poste est un rouge, jamais un tirage (l'étiquette locale n'est publiée nulle part).
docker image inspect "$KZ_PG_IMAGE" >/dev/null 2>&1 || rouge "image PostgreSQL absente du poste ($KZ_PG_IMAGE) ; bash harness/run-plancher.sh la construit."
docker run -d --rm --pull never --name "$PG" --network none --user postgres -e POSTGRES_HOST_AUTH_METHOD=trust "$KZ_PG_IMAGE" >/dev/null || rouge "conteneur PostgreSQL non lancé ($KZ_PG_IMAGE)."
# Le serveur d'initialisation répond sur le socket puis redémarre : attendre le TCP local, borné.
pret=0
for _ in $(seq 1 60); do
  docker exec "$PG" pg_isready -q -h 127.0.0.1 -U postgres 2>/dev/null && { pret=1; break; }
  sleep 1
done
[ "$pret" -eq 1 ] || rouge "PostgreSQL non prêt en 60 s."

psql_() { docker exec -i "$PG" psql -h 127.0.0.1 -U postgres -d "$1" -q -v ON_ERROR_STOP=1 -X "${@:2}"; }
dump() {  # schéma seul, privilèges compris ; sans les lignes \restrict aléatoires de pg_dump ≥ 17.6
  docker exec "$PG" pg_dump -h 127.0.0.1 -U postgres --schema-only "$1" | grep -v -E '^\\(un)?restrict '
}
if [ -f "$KZ_RACINE/harness/migrations-prealable.sql" ]; then
  psql_ postgres -1 < "$KZ_RACINE/harness/migrations-prealable.sql" >/dev/null || rouge "préalable des migrations refusé."
fi

T="$(mktemp -d)"; trap 'docker rm -f "$PG" >/dev/null 2>&1; rm -rf "$T"' EXIT
n=0; base=0
while IFS= read -r dossier; do
  base=$((base + 1)); db="plancher_$base"
  psql_ postgres -c "CREATE DATABASE $db" >/dev/null || rouge "base jetable non créée."
  dump "$db" > "$T/a"; dump "$db" > "$T/b"
  cmp -s "$T/a" "$T/b" || rouge "témoin : deux dumps d'une base inchangée diffèrent ; la comparaison ne prouverait rien."
  for up in $(printf '%s\n' "${ups[@]}" | grep -F "$dossier/" | grep '\.up\.sql$' | sort); do
    down="${up%.up.sql}.down.sql"
    dump "$db" > "$T/avant"
    psql_ "$db" -1 < "$KZ_RACINE/$up" >/dev/null 2>"$T/err" || { sed 's/^/    /' "$T/err"; rouge "$up : la montée échoue."; }
    dump "$db" > "$T/monte"
    psql_ "$db" -1 < "$KZ_RACINE/$down" >/dev/null 2>"$T/err" || { sed 's/^/    /' "$T/err"; rouge "$down : la descente échoue."; }
    dump "$db" > "$T/descendu"
    if ! cmp -s "$T/avant" "$T/descendu"; then
      diff "$T/avant" "$T/descendu" | head -20 | sed 's/^/    /'
      rouge "$down : la descente ne rend pas le schéma d'avant la montée."
    fi
    psql_ "$db" -1 < "$KZ_RACINE/$up" >/dev/null 2>"$T/err" || { sed 's/^/    /' "$T/err"; rouge "$up : la seconde montée échoue."; }
    dump "$db" > "$T/remonte"
    if ! cmp -s "$T/monte" "$T/remonte"; then
      diff "$T/monte" "$T/remonte" | head -20 | sed 's/^/    /'
      rouge "$up : la seconde montée ne rend pas le schéma de la première."
    fi
    n=$((n + 1))
  done
done < <(printf '%s\n' "${ups[@]}" | xargs -n1 dirname | sort -u)
echo "  ✓ migrations : $n rejouée(s) montée, descente, montée sur base jetable ($KZ_PG_IMAGE), schéma identique"
