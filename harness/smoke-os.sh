# shellcheck shell=bash
# Smoke de l'OS d'associé livré (story 4.5), sourcé par harness/livrer-local.sh et par son autotest
# (harness/autotest-livraison.sh). Deux preuves, sans jeton ni donnée :
#   - le processus vit : `GET /sante` → 200 ;
#   - une commande sans jeton est refusée : `POST /v1/commandes` → 401 (FR-006 : pas de jeton, pas
#     d'écriture). Un 2xx, un 5xx ou un silence rougissent.
# smoke_os <adresse de base> : 0 si les deux tiennent.
smoke_os() {
  local b="$1" c
  c="$(curl -s -o /dev/null -w '%{http_code}' --max-time 8 "$b/sante" 2>/dev/null)"
  [ "$c" = 200 ] || { echo "smoke: 🔴 $b/sante : HTTP $c, attendu 200"; return 1; }
  c="$(curl -s -o /dev/null -w '%{http_code}' --max-time 8 -X POST -H 'Content-Type: application/json' \
    --data-binary '{"type":"proposer"}' "$b/v1/commandes" 2>/dev/null)"
  [ "$c" = 401 ] || { echo "smoke: 🔴 commande sans jeton : HTTP $c, attendu 401"; return 1; }
  echo "smoke: 🟢 $b : /sante 200 ; commande sans jeton refusée (401)"
}

# pret_os <adresse de base> [délai en s, 180] : `/pret` à 200 dans le délai (story 4.5b : base,
# OpenBao, Keycloak joignables depuis l'OS et vue reconstruite). 0 si oui.
pret_os() {
  local b="$1" delai="${2:-180}" debut c
  debut=$(date +%s)
  while :; do
    c="$(curl -s -o /dev/null -w '%{http_code}' --max-time 8 "$b/pret" 2>/dev/null)"
    [ "$c" = 200 ] && return 0
    [ $(( $(date +%s) - debut )) -lt "$delai" ] || { echo "smoke: 🔴 $b/pret : HTTP $c après ${delai} s, attendu 200"; return 1; }
    sleep 3
  done
}
