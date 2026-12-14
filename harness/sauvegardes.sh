# shellcheck shell=bash
# Garage de sauvegarde hors de la grappe et kit de reprise (story 4.6, ADR-020). Sourcé après
# harness/terrain-lever.sh (etape, echec, sec, bao_racine, attendre_openbao_scelle), avec T, L,
# KZ_GRAPPE, KZ_SOUS_RESEAU, FLUX et versions.env (GARAGE_IMAGE).
#
# L'appelant définit :
#   KZ_SAUVEGARDES_ETAT  dossier d'état, hors dépôt et hors grappe (livraison :
#                        ~/.local/state/kongruenz-sauvegardes/<instance> ; gates : dossier jetable)
#   KZ_SAUVEGARDES_NOM   nom du conteneur Docker (kz-sauvegardes-<instance>)
#   KZ_SAUVEGARDES_PORT  port S3 sur 127.0.0.1 ; l'administration prend le port suivant
# Dans l'état :
#   garage/   configuration (secret RPC, jeton d'administration ; droits 600), métadonnées, données ;
#   kit/      le kit de reprise : cle-reprise-test.txt (clé age de TEST ; en production tenue par les
#             associés, hors du poste, ADR-020 point ouvert 2), cles-s3.age (identifiants des deux
#             buckets, tirés une fois), parts-openbao-g<N>.age (parts et jeton racine de l'OpenBao
#             qui a signé la base de génération N ; son instantané : openbao/g<N>.snap dans le bucket
#             sauvegardes-confiance), generation (numéro de la dernière base allouée), restaurable
#             (dernière génération dont la sauvegarde de base ET l'OpenBao sont gardés : la source
#             d'une reconstruction), origine-g<N> (pour une base restaurée : génération source et
#             instant), preuve (dernière preuve consignée).
# Le conteneur survit à la destruction de la grappe ; il ne se retire que par un geste explicite.
SV_BUCKETS="archives-base sauvegardes-confiance"
SV_HOTE=250  # adresse du Garage de sauvegarde dans le réseau Docker de l'instance : <préfixe>.0.250

sv_kit() { echo "$KZ_SAUVEGARDES_ETAT/kit"; }
sv_generation() { cat "$(sv_kit)/generation" 2>/dev/null || echo 0; }
sv_restaurable() { cat "$(sv_kit)/restaurable" 2>/dev/null || echo 0; }
# sv_origine : la génération source de la base courante si elle est restaurée, sinon rien.
sv_origine() { local f; f="$(sv_kit)/origine-g$(sv_generation)"; [ -f "$f" ] && cut -f1 "$f"; return 0; }
# sauvegardes_restaurable : la génération courante devient la source des reconstructions (appelé
# après sauvegarde_de_base et openbao_sauvegarder, au bout d'une livraison verte).
sauvegardes_restaurable() {
  [ -f "$(sv_kit)/parts-openbao-g$(sv_generation).age" ] || echec "génération $(sv_generation) sans parts d'OpenBao : non restaurable"
  sv_generation >"$(sv_kit)/restaurable"
  echo "  génération $(sv_generation) restaurable (sauvegarde de base, instantané et parts d'OpenBao gardés)"
}
sv_pub() { age-keygen -y "$(sv_kit)/cle-reprise-test.txt"; }
sv_hex() { od -An -N"$1" -tx1 /dev/urandom | tr -d ' \n'; }

sv_admin() {  # <point d'API v2> [options curl]
  curl -s -f --max-time 20 -K "$T/sv-admin.curl" -H 'Content-Type: application/json' \
    "http://127.0.0.1:$((KZ_SAUVEGARDES_PORT + 1))/v2/$1" "${@:2}"
}

# sauvegardes_lever : configuration et kit tirés une fois, conteneur démarré, deux buckets et leurs
# clés (importées depuis le kit). Rejouable : rien de ce qui existe n'est retiré. Exporte
# KZ_CLES_SAUVEGARDES (identifiants en clair dans $T, droits 600) pour secrets-dev.py.
sauvegardes_lever() {
  etape "Garage de sauvegarde hors de la grappe ($KZ_SAUVEGARDES_NOM, ADR-020)"
  local g="$KZ_SAUVEGARDES_ETAT/garage" k b
  k="$(sv_kit)"
  mkdir -p "$g/meta" "$g/data" "$k" && chmod 700 "$KZ_SAUVEGARDES_ETAT" "$g" "$k" || echec "état des sauvegardes"
  if [ ! -f "$g/garage.toml" ]; then
    ( umask 077; cat >"$g/garage.toml" <<EOF
metadata_dir = "/var/lib/garage/meta"
data_dir = "/var/lib/garage/data"
db_engine = "sqlite"
replication_factor = 1
rpc_bind_addr = "0.0.0.0:3901"
rpc_public_addr = "127.0.0.1:3901"
rpc_secret = "$(sv_hex 32)"

[s3_api]
s3_region = "garage"
api_bind_addr = "0.0.0.0:3900"
root_domain = ".s3.sauvegardes.invalid"

[admin]
api_bind_addr = "0.0.0.0:3903"
admin_token = "$(sv_hex 32)"
EOF
    ) || echec "configuration du Garage de sauvegarde"
    echo "  configuration tirée une fois (secret RPC et jeton d'administration locaux, droits 600)"
  fi
  if [ ! -f "$k/cle-reprise-test.txt" ]; then
    age-keygen -o "$k/cle-reprise-test.txt" 2>/dev/null || echec "clé de reprise"
    echo "  clé age de reprise de TEST créée (en production : tenue par les associés, hors du poste)"
  fi
  chmod 600 "$k/cle-reprise-test.txt"
  if [ ! -f "$k/cles-s3.age" ]; then
    python3 -c 'import json, secrets, sys; print(json.dumps({b: ["GK" + secrets.token_hex(12), secrets.token_hex(32)] for b in sys.argv[1:]}))' $SV_BUCKETS \
      | age -r "$(sv_pub)" -o "$k/cles-s3.age" || echec "identifiants des buckets de sauvegarde"
    echo "  identifiants des deux buckets tirés une fois, chiffrés dans le kit"
  fi
  ( umask 077; age -d -i "$k/cle-reprise-test.txt" "$k/cles-s3.age" >"$T/cles-sauvegardes.json" ) || echec "kit de reprise illisible"
  export KZ_CLES_SAUVEGARDES="$T/cles-sauvegardes.json"

  if ! docker inspect "$KZ_SAUVEGARDES_NOM" >/dev/null 2>&1; then
    docker run -d --name "$KZ_SAUVEGARDES_NOM" --user "$(id -u):$(id -g)" --label kongruenz.coop/role=sauvegardes \
      -p "127.0.0.1:$KZ_SAUVEGARDES_PORT:3900" -p "127.0.0.1:$((KZ_SAUVEGARDES_PORT + 1)):3903" \
      -v "$g/garage.toml:/etc/garage.toml:ro" -v "$g/meta:/var/lib/garage/meta" -v "$g/data:/var/lib/garage/data" \
      "$GARAGE_IMAGE" /garage server --single-node >"$T/sv-run.log" 2>&1 || { tail -5 "$T/sv-run.log"; echec "démarrage du Garage de sauvegarde"; }
  elif [ "$(docker inspect -f '{{.State.Running}}' "$KZ_SAUVEGARDES_NOM")" != true ]; then
    docker start "$KZ_SAUVEGARDES_NOM" >/dev/null || echec "redémarrage du Garage de sauvegarde"
  fi
  ( umask 077; printf 'header = "Authorization: Bearer %s"\n' "$(sed -n 's/^admin_token = "\(.*\)"$/\1/p' "$g/garage.toml")" >"$T/sv-admin.curl" )
  timeout 90 bash -c 'until curl -s -f --max-time 3 -K "$1" "http://127.0.0.1:$2/v2/GetClusterStatus" 2>/dev/null \
      | python3 -c "import json,sys; d=json.load(sys.stdin); sys.exit(0 if d[\"layoutVersion\"] >= 1 and all(n[\"isUp\"] for n in d[\"nodes\"]) else 1)" 2>/dev/null; do sleep 2; done' \
    _ "$T/sv-admin.curl" "$((KZ_SAUVEGARDES_PORT + 1))" \
    || { docker logs --tail 20 "$KZ_SAUVEGARDES_NOM" 2>&1 | sed 's/^/    /'; echec "Garage de sauvegarde sans disposition (--single-node)"; }
  local id bid
  for b in $SV_BUCKETS; do
    id="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))[sys.argv[2]][0])' "$KZ_CLES_SAUVEGARDES" "$b")"
    if ! sv_admin "GetKeyInfo?id=$id" >/dev/null 2>&1; then
      python3 -c 'import json,sys; i,k=json.load(open(sys.argv[1]))[sys.argv[2]]; print(json.dumps({"accessKeyId":i,"secretAccessKey":k,"name":"cle-"+sys.argv[2]}))' "$KZ_CLES_SAUVEGARDES" "$b" \
        | sv_admin ImportKey --data-binary @- >/dev/null || echec "import de la clé du bucket $b"
    fi
    bid="$(sv_admin "GetBucketInfo?globalAlias=$b" 2>/dev/null | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])' 2>/dev/null)" \
      || bid="$(printf '{"globalAlias":"%s"}' "$b" | sv_admin CreateBucket --data-binary @- | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])')" \
      || echec "création du bucket $b"
    printf '{"bucketId":"%s","accessKeyId":"%s","permissions":{"read":true,"write":true,"owner":false}}' "$bid" "$id" \
      | sv_admin AllowBucketKey --data-binary @- >/dev/null || echec "droit de la clé sur $b"
    ( umask 077; python3 -c 'import json,sys; i,k=json.load(open(sys.argv[1]))[sys.argv[2]]; print(f"user = \"{i}:{k}\"")' "$KZ_CLES_SAUVEGARDES" "$b" >"$T/s3-$b.curl" )
  done
  echo "  $KZ_SAUVEGARDES_NOM : un nœud, buckets $SV_BUCKETS, clés propres (kit) ; état : $KZ_SAUVEGARDES_ETAT"
}

# sauvegardes_brancher : le conteneur rejoint le réseau Docker de la grappe à l'adresse déclarée dans
# flux.yaml (cible `sauvegardes`), seule ouverture : os-pg → sauvegardes, TCP 3900.
sauvegardes_brancher() {
  local ip="$KZ_SOUS_RESEAU.0.$SV_HOTE" decl vu
  decl="$(python3 -c 'import yaml,sys; print(yaml.safe_load(open(sys.argv[1]))["cibles"]["sauvegardes"]["cidr"])' "$FLUX")"
  [ "$ip/32" = "$decl" ] || echec "adresse du Garage de sauvegarde ($ip) ≠ cible déclarée ($decl)"
  vu="$(docker inspect -f "{{with index .NetworkSettings.Networks \"k3d-$KZ_GRAPPE\"}}{{.IPAddress}}{{end}}" "$KZ_SAUVEGARDES_NOM" 2>/dev/null)"
  if [ -z "$vu" ]; then
    docker network connect --ip "$ip" "k3d-$KZ_GRAPPE" "$KZ_SAUVEGARDES_NOM" || echec "branchement au réseau k3d-$KZ_GRAPPE"
    vu="$ip"
  fi
  [ "$vu" = "$ip" ] || echec "Garage de sauvegarde branché en $vu, déclaré en $ip"
  echo "  branché à k3d-$KZ_GRAPPE en $ip (cible déclarée ; seul flux : os-pg → sauvegardes, TCP 3900)"
}

# sauvegardes_debrancher : avant la destruction de la grappe (sinon son réseau ne se retire pas).
sauvegardes_debrancher() {
  docker network disconnect -f "k3d-$KZ_GRAPPE" "$KZ_SAUVEGARDES_NOM" >/dev/null 2>&1
  return 0
}

# sauvegardes_retirer : conteneur et état supprimés (gates : sauvegardes jetables ; jamais appelé par
# la livraison, qui les garde).
sauvegardes_retirer() {
  docker rm -f "$KZ_SAUVEGARDES_NOM" >/dev/null 2>&1
  rm -rf "$KZ_SAUVEGARDES_ETAT"
  return 0
}

# sauvegardes_generation_neuve [<génération source> [<instant>]] : une base neuve prend la génération
# suivante. Sans source, elle naît vide (initdb) ; avec, elle est restaurée depuis l'archive de la
# source (ADR-020 § 5 et 6). Le mode est choisi par l'appelant, jamais déduit de l'archive.
sauvegardes_generation_neuve() {
  local k n
  k="$(sv_kit)"; n=$(( $(sv_generation) + 1 ))
  if [ -n "${1:-}" ]; then printf '%s\t%s\n' "$1" "${2:-}" >"$k/origine-g$n"; else rm -f "$k/origine-g$n"; fi
  echo "$n" >"$k/generation"
  if [ -z "${1:-}" ]; then echo "  base de génération $n (archive : os-pg-g$n), neuve"
  else echo "  base de génération $n (archive : os-pg-g$n), restaurée depuis os-pg-g$1 ; instant : ${2:-le dernier archivé}"; fi
}

# sauvegardes_rendre_os_pg <os-pg.yaml de l'artefact> : nom d'archive de la génération courante ; pour
# une base restaurée, amorce `recovery` depuis l'archive de sa source (CNPG 1.31, annexe B).
sauvegardes_rendre_os_pg() {
  local n origine=""
  n="$(sv_generation)"; [ "$n" -ge 1 ] || echec "aucune génération de base dans le kit"
  [ -f "$(sv_kit)/origine-g$n" ] && origine="$(cat "$(sv_kit)/origine-g$n")"
  python3 - "$1" "$n" "$origine" <<'PY' || echec "rendu de os-pg pour la génération $n"
import copy, sys, yaml
chemin, n, origine = sys.argv[1], sys.argv[2], sys.argv[3]
c = yaml.safe_load(open(chemin))
arch = c["spec"]["backup"]["barmanObjectStore"]
arch["serverName"] = f"os-pg-g{n}"
if origine:
    source, _, instant = origine.partition("\t")
    ext = copy.deepcopy(arch)
    ext["serverName"] = f"os-pg-g{source}"
    ext.pop("wal", None)
    init = c["spec"]["bootstrap"]["initdb"]
    rec = {"source": "origine", "database": init["database"], "owner": init["owner"], "secret": init["secret"]}
    if instant:
        rec["recoveryTarget"] = {"targetTime": instant}
    c["spec"]["bootstrap"] = {"recovery": rec}
    c["spec"]["externalClusters"] = [{"name": "origine", "barmanObjectStore": ext}]
yaml.safe_dump(c, open(chemin, "w"), sort_keys=False)
PY
  local src
  src="$(printf '%s' "$origine" | cut -f1)"
  if [ -n "$origine" ]; then echo "  os-pg rendue : archive os-pg-g$n, amorce recovery depuis os-pg-g$src"
  else echo "  os-pg rendue : archive os-pg-g$n, base neuve"; fi
}

# sauvegardes_source_presente <génération> : l'archive de la génération porte au moins une sauvegarde
# de base. Sinon la reconstruction s'arrête en rouge (jamais de base vide en silence).
sauvegardes_source_presente() {
  local c
  c="$(s3 archives-base GET "archives-base?list-type=2&prefix=os-pg-g$1/base/")"
  [ "$c" = 200 ] || { echo "  liste de l'archive os-pg-g$1 : HTTP $c"; return 1; }
  grep -q "<Key>os-pg-g$1/base/" "$T/s3.out" || { echo "  aucune sauvegarde de base sous os-pg-g$1/base/"; return 1; }
  return 0
}

# sauvegarde_de_base : une sauvegarde de base de la génération courante, attendue terminée.
sauvegarde_de_base() {
  local nom="os-pg-g$(sv_generation)-$(date -u +%Y%m%d%H%M%S)"
  kubectl apply -f - >/dev/null <<EOF || echec "sauvegarde de base"
apiVersion: postgresql.cnpg.io/v1
kind: Backup
metadata:
  name: $nom
  namespace: donnees
spec:
  cluster:
    name: os-pg
  method: barmanObjectStore
EOF
  timeout 900 bash -c 'while :; do
    ph="$(kubectl -n donnees get backup "$1" -o jsonpath="{.status.phase}")"
    case "$ph" in completed) exit 0 ;; failed) exit 1 ;; esac; sleep 5
  done' _ "$nom" || { kubectl -n donnees get backup "$nom" -o yaml | tail -20; echec "sauvegarde de base $nom non terminée"; }
  echo "  sauvegarde de base $nom : terminée"
}

# openbao_sauvegarder : instantané d'OpenBao déposé dans le Garage de sauvegarde (jamais avec les
# parts) et, ensemble, les parts de cet OpenBao gardées chiffrées dans le kit ; les deux sous la
# génération de la base courante, qu'il a signée (une levée neuve n'écrase donc pas l'OpenBao d'une
# génération plus ancienne).
openbao_sauvegarder() {
  local c n
  n="$(sv_generation)"
  bao_racine "bao operator raft snapshot save /tmp/instantane.snap" >/dev/null || echec "instantané d'OpenBao"
  kubectl -n confiance exec openbao-0 -- cat /tmp/instantane.snap >"$T/instantane-openbao.snap"
  kubectl -n confiance exec openbao-0 -- rm -f /tmp/instantane.snap
  [ -s "$T/instantane-openbao.snap" ] || echec "instantané d'OpenBao vide"
  c="$(s3 sauvegardes-confiance PUT "sauvegardes-confiance/openbao/g$n.snap" --data-binary @"$T/instantane-openbao.snap")"
  [ "$c" = 200 ] || echec "dépôt de l'instantané d'OpenBao (HTTP $c)"
  age -d -i "$L/cle-age-test-zone-2.txt" "$L/parts-openbao.age" | age -r "$(sv_pub)" -o "$(sv_kit)/parts-openbao-g$n.age" \
    || echec "parts d'OpenBao dans le kit"
  chmod 600 "$(sv_kit)/parts-openbao-g$n.age"
  echo "  instantané d'OpenBao g$n ($(stat -c %s "$T/instantane-openbao.snap") octets) au Garage de sauvegarde ; ses parts dans le kit, chiffrées"
}

# openbao_restaurer <génération> : sur un OpenBao neuf (à vide), initialisation jetable, instantané
# de la génération appliqué de force (sys/storage/raft/snapshot-force), puis descellement par les
# parts DE L'INSTANTANÉ (kit). Avant la base (ADR-020 § 7) ; les parts jetables ne sont pas gardées.
openbao_restaurer() {
  etape "OpenBao restauré depuis le Garage de sauvegarde (génération $1), avant la base"
  local c J="$T/openbao-jetable" e P="$(sv_kit)/parts-openbao-g$1.age"
  [ -f "$P" ] || echec "kit sans parts d'OpenBao pour la génération $1 : rien à restaurer"
  attendre_openbao_scelle
  if { kubectl -n confiance exec openbao-0 -- bao status -format=json 2>/dev/null || true; } | grep -q '"initialized": true'; then
    echo "  OpenBao déjà initialisé (rejeu d'une base restaurée) : rien n'est réinitialisé"
    return 0
  fi
  c="$(s3 sauvegardes-confiance GET "sauvegardes-confiance/openbao/g$1.snap")"
  [ "$c" = 200 ] && [ -s "$T/s3.out" ] || echec "instantané d'OpenBao absent du Garage de sauvegarde (HTTP $c)"
  mv "$T/s3.out" "$T/reprise.snap"
  mkdir -p "$J" && chmod 700 "$J" && cp "$L/cle-age-test-zone-2.txt" "$J/"
  KZ_LOCAL="$J" bash "$KZ_RACINE/harness/deverrouiller-openbao.sh" --initialiser >/dev/null || echec "initialisation jetable d'OpenBao"
  kubectl -n confiance exec -i openbao-0 -- sh -c 'cat >/tmp/reprise.snap' <"$T/reprise.snap" || echec "copie de l'instantané"
  age -d -i "$J/cle-age-test-zone-2.txt" "$J/parts-openbao.age" | python3 -c 'import json,sys; print(json.load(sys.stdin)["root_token"])' \
    | kubectl -n confiance exec -i openbao-0 -- sh -c 'read -r BAO_TOKEN; export BAO_TOKEN; bao operator raft snapshot restore -force /tmp/reprise.snap' >/dev/null \
    || echec "application de l'instantané"
  kubectl -n confiance exec openbao-0 -- rm -f /tmp/reprise.snap
  rm -rf "$J" "$T/reprise.snap"
  age -d -i "$(sv_kit)/cle-reprise-test.txt" "$P" | age -r "$(age-keygen -y "$L/cle-age-test-zone-2.txt")" -o "$L/parts-openbao.age" \
    || echec "parts du kit illisibles"
  chmod 600 "$L/parts-openbao.age"
  # Après l'application, OpenBao porte la barrière de l'instantané, éventuellement un peu plus tard
  # (il peut se sceller de lui-même) : jusqu'à ce que la clé de transit se lise avec le jeton racine
  # DU KIT, on descelle par les parts du kit s'il est scellé, et on réessaie (borné).
  local debut=$(date +%s) scelle
  until bao_racine "bao read transit/keys/signature-audit" >/dev/null 2>&1; do
    [ $(( $(date +%s) - debut )) -lt 180 ] || echec "OpenBao restauré : clé de transit illisible avec le jeton du kit après 180 s"
    scelle="$({ kubectl -n confiance exec openbao-0 -- bao status -format=json 2>/dev/null || true; } | python3 -c 'import json,sys; print(str(json.load(sys.stdin)["sealed"]).lower())' 2>/dev/null)"
    if [ "$scelle" = true ]; then
      echo "  instantané appliqué : OpenBao scellé, descellement par les parts du kit"
      KZ_LOCAL="$L" bash "$KZ_RACINE/harness/deverrouiller-openbao.sh" >/dev/null || true
    fi
    sleep 3
  done
  echo "  OpenBao restauré : descellé par les parts de l'instantané, clé signature-audit présente"
}
