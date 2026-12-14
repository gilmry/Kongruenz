#!/usr/bin/env bash
# Gate `services` : les adaptateurs contre de vrais services, en conteneurs Docker éphémères.
#
# - Conteneurs `kz-test-<service>-<pid>`, publiés sur 127.0.0.1 à un port tiré par Docker,
#   mémoire plafonnée, lancés un à un. Le trap n'arrête QUE les conteneurs lancés ici.
# - Mots de passe tirés au lancement (jamais écrits dans le dépôt), passés aux tests par
#   l'environnement (KZ_SERVICES=1, KZ_PG_ADMIN, KZ_PG_APP, KZ_BAO_ADRESSE, KZ_BAO_JETON,
#   KZ_BAO_RACINE, KZ_KC_ADRESSE, KZ_KC_MDP, KZ_KC_SECRET_AGENT, KZ_KC_SECRET_EXECUTANT,
#   KZ_KC_HOTE_DECONNEXION, KZ_KC_PORT_DECONNEXION).
# - Tests `#[ignore]` joués avec `--ignored` ; le gate échoue si aucun test n'a tourné.
# - Le verrou commun n'est tenu que pendant cargo (lourd), pas pendant la vie des conteneurs.
#
# Hors `ci.sh` par défaut (il lève des conteneurs) : `KZ_SERVICES=1 bash harness/ci.sh` l'ajoute.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
cd "$KZ_RACINE"

KZ_PG_IMAGE="${KZ_PG_IMAGE:-postgres:18-alpine}"
KZ_BAO_IMAGE="${KZ_BAO_IMAGE:-quay.io/openbao/openbao:2.7.3}"
KZ_KC_IMAGE="${KZ_KC_IMAGE:-quay.io/keycloak/keycloak:26.8.2}"
LANCES=()
nettoyer() {
  local c
  for c in "${LANCES[@]}"; do docker rm -f "$c" >/dev/null 2>&1 || true; done
}
mot_de_passe() { head -c 18 /dev/urandom | base64 | tr -dc 'A-Za-z0-9'; }

# attendre <marqueur> <secondes> <commande…> : rejoue la commande jusqu'au succès ou au délai.
attendre() {
  local marqueur="$1" delai="$2"; shift 2
  local fin=$((SECONDS + delai))
  until "$@" >/dev/null 2>&1; do
    if [ "$SECONDS" -ge "$fin" ]; then echo "services: 🔴 délai dépassé : $marqueur"; return 1; fi
    sleep 1
  done
  echo "  ✓ $marqueur"
}

compter() { # compter <journal> : somme des « N passed » des lignes « test result »
  sed -n 's/^test result: [a-zA-Z]*\. \([0-9]*\) passed.*/\1/p' "$1" | awk '{s+=$1} END {print s+0}'
}

journal="$(mktemp)"
royaumes="$(mktemp -d)"
trap 'nettoyer; rm -f "$journal"; rm -rf "$royaumes"' EXIT

# --- PostgreSQL (story 1.7) ---------------------------------------------------------------
pg="kz-test-pg-$$"
admin="$(mot_de_passe)"; app="$(mot_de_passe)"
docker run -d --rm --name "$pg" --memory 512m -e POSTGRES_PASSWORD="$admin" \
  -p 127.0.0.1::5432 "$KZ_PG_IMAGE" >/dev/null
LANCES+=("$pg")
# Pendant l'initialisation, le serveur provisoire n'écoute que sur la socket : la sonde TCP
# ne répond qu'au serveur définitif.
attendre "postgres prêt ($pg)" 90 docker exec "$pg" pg_isready -h 127.0.0.1 -U postgres
port="$(docker port "$pg" 5432/tcp | head -1 | sed 's/.*://')"
docker exec -i "$pg" psql -q -U postgres -v ON_ERROR_STOP=1 \
  -c "CREATE ROLE kongruenz_app LOGIN PASSWORD '$app'" >/dev/null
for m in crates/kongruenz-postgres/migrations/*.up.sql; do
  docker exec -i "$pg" psql -q -U postgres -v ON_ERROR_STOP=1 < "$m" >/dev/null
done
echo "  ✓ migrations 0001, 0002 et rôle applicatif"

# --- OpenBao transit (story 1.9) --------------------------------------------------------------
# Serveur de dev (en mémoire, descellé, jeton racine tiré ici). Le jeton applicatif n'a que la
# politique `kz-signer` : signer avec kz-audit et kz-rotation, lire leur description.
bao="kz-test-bao-$$"
racine="$(mot_de_passe)"
docker run -d --rm --name "$bao" --memory 256m \
  -e BAO_DEV_ROOT_TOKEN_ID="$racine" -e BAO_DEV_LISTEN_ADDRESS=0.0.0.0:8200 \
  -p 127.0.0.1::8200 "$KZ_BAO_IMAGE" >/dev/null
LANCES+=("$bao")
bao_exec() { docker exec -e BAO_ADDR=http://127.0.0.1:8200 -e BAO_TOKEN="$racine" -i "$bao" bao "$@"; }
attendre "openbao prêt ($bao)" 60 bao_exec status
bao_exec secrets enable transit >/dev/null
bao_exec write -f transit/keys/kz-audit type=ed25519 >/dev/null
bao_exec write -f transit/keys/kz-rotation type=ed25519 >/dev/null
bao_exec write -f transit/keys/kz-exportable type=ed25519 exportable=true >/dev/null
bao_exec write -f transit/keys/kz-aes type=aes256-gcm96 >/dev/null
bao_exec policy write kz-signer - >/dev/null <<'POLITIQUE'
path "transit/sign/kz-audit" { capabilities = ["update"] }
path "transit/sign/kz-rotation" { capabilities = ["update"] }
path "transit/keys/kz-audit" { capabilities = ["read"] }
path "transit/keys/kz-rotation" { capabilities = ["read"] }
path "transit/keys/kz-exportable" { capabilities = ["read"] }
path "transit/keys/kz-aes" { capabilities = ["read"] }
POLITIQUE
# Durée de 4 h : l'attente du verrou commun (lourd) peut dépasser 30 min quand d'autres gates
# tournent ; le serveur de dev et son jeton disparaissent à la fin du gate.
jeton_app="$(bao_exec token create -policy=kz-signer -ttl=4h -field=token)"
echo "  ✓ transit, clés et politique kz-signer"
port_bao="$(docker port "$bao" 8200/tcp | head -1 | sed 's/.*://')"

# --- Keycloak (story 1.8) -------------------------------------------------------------------
# Mode dev, deux royaumes fictifs importés (kz-essai, kz-autre) depuis le modèle versionné ; le
# mot de passe de l'utilisateur fictif est tiré ici. L'émetteur suit l'adresse appelée
# (127.0.0.1:<port>), le jeton et le JWKS sont donc demandés à la même adresse.
# Déconnexion back-channel (story 1.10) : Keycloak poste le `logout_token` à l'URL inscrite sur
# le client de connexion ; le test l'écoute sur la passerelle du pont Docker, à un port libre tiré
# ici (KZ_KC_HOTE_DECONNEXION, KZ_KC_PORT_DECONNEXION).
kc="kz-test-kc-$$"
mdp_kc="$(mot_de_passe)"
# Story L.3 : secrets des jetons machine du déploiement (agent demandeur, exécutant), tirés ici.
secret_agent="$(mot_de_passe)"; secret_executant="$(mot_de_passe)"
hote_dec="$(docker network inspect bridge -f '{{(index .IPAM.Config 0).Gateway}}')"
port_dec="$(python3 -I -c 'import socket,sys; s=socket.socket(); s.bind((sys.argv[1], 0)); print(s.getsockname()[1])' "$hote_dec")"
for r in kz-essai kz-autre; do
  sed -e "s/__ROYAUME__/$r/" -e "s/__MDP__/$mdp_kc/" \
    -e "s/__SECRET_AGENT__/$secret_agent/" -e "s/__SECRET_EXECUTANT__/$secret_executant/" \
    -e "s/__HOTE_DECONNEXION__/$hote_dec/" -e "s/__PORT_DECONNEXION__/$port_dec/" \
    harness/keycloak/royaume.json.modele > "$royaumes/$r.json"
done
# Le dossier reste en 700 : l'image tourne sous l'uid 1000, celui du poste [à confirmer ailleurs].
docker run -d --rm --name "$kc" --memory 768m -e JAVA_OPTS_KC_HEAP="-Xms128m -Xmx384m" \
  -v "$royaumes:/opt/keycloak/data/import:ro" -p 127.0.0.1::8080 \
  "$KZ_KC_IMAGE" start-dev --import-realm >/dev/null
LANCES+=("$kc")
port_kc="$(docker port "$kc" 8080/tcp | head -1 | sed 's/.*://')"
kc_pret() { curl -fsS "http://127.0.0.1:$port_kc/realms/kz-autre/.well-known/openid-configuration"; }
attendre "keycloak prêt ($kc)" 240 kc_pret

export KZ_SERVICES=1
export KZ_BAO_ADRESSE="http://127.0.0.1:$port_bao"
export KZ_BAO_JETON="$jeton_app"
export KZ_BAO_RACINE="$racine"
export KZ_PG_ADMIN="postgres://postgres:$admin@127.0.0.1:$port/postgres"
export KZ_PG_APP="postgres://kongruenz_app:$app@127.0.0.1:$port/postgres"
export KZ_KC_ADRESSE="http://127.0.0.1:$port_kc"
export KZ_KC_MDP="$mdp_kc"
export KZ_KC_SECRET_AGENT="$secret_agent"
export KZ_KC_SECRET_EXECUTANT="$secret_executant"
export KZ_KC_HOTE_DECONNEXION="$hote_dec"
export KZ_KC_PORT_DECONNEXION="$port_dec"

lourd cargo test --quiet -p kongruenz-postgres -p kongruenz-openbao -p kongruenz-keycloak -p associe-postgres -p kongruenz-monolith --test services \
  -- --ignored --test-threads=1 \
  2>&1 | tee "$journal" || { echo "services: 🔴 un test échoue (voir ci-dessus)."; exit 1; }

n="$(compter "$journal")"
[ "$n" -gt 0 ] || { echo "services: 🔴 aucun test n'a tourné."; exit 1; }
echo "services: 🟢 $n test(s) contre de vrais services."
