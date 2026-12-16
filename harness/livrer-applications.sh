#!/usr/bin/env bash
# Livraison des applications d'essai (story D.1) dans la grappe locale livrée par la story 4.5
# (`kongruenz-livre`, poste-k3d × dev, harness/livrer-local.sh), par Flux, depuis cette branche, puis
# LAISSÉES LEVÉES. Données fictives seulement : secrets de test tirés au hasard, chiffrés par SOPS vers
# la clé age de test de la zone 1 que Flux détient déjà ; aucune clé privée écrite sur le disque.
#
# Usage : bash harness/livrer-applications.sh [taginy] [carnet]   livre ou met à jour (défaut : les deux)
#         bash harness/livrer-applications.sh --etat               smoke des applications, adresses
#         bash harness/livrer-applications.sh --acces              relance les accès du poste
#         bash harness/livrer-applications.sh --couper-acces       arrête les accès du poste
#         bash harness/livrer-applications.sh --retirer <app>      retire l'application (sa
#                                                                   Kustomization, donc tout ce qu'elle porte)
#         bash harness/livrer-applications.sh --publier [taginy] [carnet]
#                                     story L.5 : publie sans déployer. Images, piles et artefact du
#                                     commit poussés sous l'étiquette du commit SEULE (« dev » ne bouge
#                                     pas) ; ni amorce Flux, ni attente, ni smoke. Exige un deploiement/
#                                     propre. C'est l'exécutant de Sluis qui déploie, après consentement
#                                     (harness/run-l5.sh).
# Réglages : KZ_GRAPPE (kongruenz-livre), KZ_REGISTRE (kongruenz-registre-livre), KZ_REGISTRE_PORT
# (5112), KZ_ATTENTE_GRAPPE (secondes d'attente que la grappe existe, défaut 0), KZ_ATTENTE_MEMOIRE
# (secondes d'attente de 1,5 Go disponibles par application, défaut 1800).
#
# Ce qu'elle ne touche pas : l'artefact `kongruenz/deploiement:dev` et les Kustomizations des zones
# (story 4.5). Les applications ont leur artefact (`kongruenz/applications:dev`), leur registre de
# charts et une Kustomization chacune (poste-k3d/flux-applications/).
# Accès du poste : un `kubectl port-forward` relancé en boucle par application, détaché de la
# session (chemin du kubelet : hors politiques réseau), sur 127.0.0.1 seulement :
#   Taginy  http://127.0.0.1:31090   (site, /api et /health relayés vers l'API)
#   Carnet  http://127.0.0.1:31091   (API, back-office ; /api/v1/sante)
# État local, hors du dépôt : $KZ_ETAT_APPLICATIONS (défaut ~/.local/state/kongruenz-applications).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
D="$KZ_RACINE/deploiement"
source "$D/versions.env"
KZ_GRAPPE="${KZ_GRAPPE:-kongruenz-livre}"
KZ_REGISTRE="${KZ_REGISTRE:-kongruenz-registre-livre}"
KZ_REGISTRE_PORT="${KZ_REGISTRE_PORT:-5112}"
# État local hors du dépôt : le gate plancher passe tout l'arbre au détecteur de secrets.
L="${KZ_ETAT_APPLICATIONS:-${XDG_STATE_HOME:-$HOME/.local/state}/kongruenz-applications}"; mkdir -p "$L"; chmod 700 "$L"
export KUBECONFIG="$L/kubeconfig"
REG="127.0.0.1:$KZ_REGISTRE_PORT"
declare -A PORT=([taginy]=31090 [carnet]=31091)
declare -A SERVICE=([taginy]=taginy-site:8080 [carnet]=carnet:8080)
declare -A SANTE=([taginy]=/health [carnet]=/api/v1/sante)
# Images construites de chaque application (harness/image-applications.sh) et leur ligne de
# versions.env : l'empreinte poussée doit être celle que le plancher analyse.
declare -A IMAGES=([taginy]="TAGINY_API:taginy-api:TAGINY_API_IMAGE TAGINY_SITE:taginy-site:TAGINY_SITE_IMAGE" [carnet]="CARNET:carnet:CARNET_IMAGE")
echec() { echo "livraison-applications: 🔴 $*"; exit 1; }
etape() { echo ""; echo "▶ $*"; }

grappe_existe() {
  k3d cluster list -o json 2>/dev/null | python3 -c 'import json,sys; sys.exit(0 if any(c["name"]==sys.argv[1] for c in json.load(sys.stdin)) else 1)' "$KZ_GRAPPE"
}

# acces <app> : port-forward relancé en boucle, détaché (setsid), marqué par un fichier de pid.
acces() {
  local a="$1" p="${PORT[$1]}" s="${SERVICE[$1]}"
  if [ -s "$L/acces-$a.pid" ] && kill -0 "$(cat "$L/acces-$a.pid")" 2>/dev/null; then return 0; fi
  ss -ltnH "sport = :$p" | grep -q . && echec "port $p de l'hôte déjà pris (accès de $a)"
  setsid nohup bash -c 'while :; do kubectl -n "$1" port-forward --address 127.0.0.1 "svc/${2%%:*}" "$3:${2##*:}"; sleep 2; done' \
    _ "$a" "$s" "$p" >"$L/acces-$a.log" 2>&1 < /dev/null &
  echo $! >"$L/acces-$a.pid"
  timeout 60 bash -c "until nc -z 127.0.0.1 $p 2>/dev/null; do sleep 1; done" || echec "accès de $a sur 127.0.0.1:$p"
  echo "  accès de $a : http://127.0.0.1:$p (boucle $(cat "$L/acces-$a.pid"), journal $L/acces-$a.log)"
}
couper_acces() {
  local a f
  for a in "${!PORT[@]}"; do
    f="$L/acces-$a.pid"; [ -s "$f" ] || continue
    kill -- -"$(cat "$f")" 2>/dev/null || kill "$(cat "$f")" 2>/dev/null; rm -f "$f"; echo "  accès de $a coupé"
  done
}

code() { curl -s -o "$T/corps" -w '%{http_code}' --max-time 10 "$@" 2>/dev/null; }

# smoke <app> : la santé répond 200 et la page d'accueil est servie (200, du HTML).
smoke() {
  local a="$1" u="http://127.0.0.1:${PORT[$1]}" c ok=0
  for _ in $(seq 1 30); do c="$(code "$u${SANTE[$a]}")"; [ "$c" = 200 ] && { ok=1; break; }; sleep 2; done
  [ "$ok" = 1 ] || { echo "  🔴 $a : santé ${SANTE[$a]} → HTTP $c"; return 1; }
  echo "  🟢 $a : santé ${SANTE[$a]} → 200"
  c="$(code "$u/")"
  if [ "$c" = 200 ] && grep -qi '<html' "$T/corps"; then echo "  🟢 $a : page d'accueil / → 200, HTML ($(wc -c <"$T/corps") octets)"
  else echo "  🔴 $a : page d'accueil / → HTTP $c"; return 1; fi
}

# controles_taginy : stockage S3 sur Garage prouvé au journal, et cloisonnement vu depuis l'API de
# Taginy (curl présent dans son image) : flux déclaré vers Garage, rien vers Carnet ni Internet.
controles_taginy() {
  local g cible r=0
  if kubectl -n taginy logs deploy/taginy-api 2>/dev/null | grep -q 'S3 bucket verified'; then echo "  🟢 taginy : stockage S3 sur Garage (bucket taginy-fichiers vérifié au démarrage)"
  else echo "  🔴 taginy : pas de « S3 bucket verified » au journal de l'API (repli sur le disque local ?)"; r=1; fi
  g="$(kubectl -n taginy exec deploy/taginy-api -- curl -s -o /dev/null -w '%{http_code}' --max-time 5 http://garage.donnees.svc.cluster.local:3900/ 2>/dev/null)"
  if [ -n "$g" ] && [ "$g" != 000 ]; then echo "  🟢 taginy-api → Garage 3900 : HTTP $g (déclaré)"; else echo "  🔴 taginy-api → Garage : refusé ($g)"; r=1; fi
  for cible in http://carnet.carnet.svc.cluster.local:8080/api/v1/sante https://1.1.1.1/; do
    g="$(kubectl -n taginy exec deploy/taginy-api -- curl -s -o /dev/null -w '%{http_code}' --max-time 5 "$cible" 2>/dev/null)"
    if [ "${g:-000}" = 000 ]; then echo "  🟢 taginy-api → $cible : refusé (non déclaré)"; else echo "  🔴 taginy-api → $cible : HTTP $g, flux non déclaré ouvert"; r=1; fi
  done
  return $r
}

PUBLIER_SEUL=""
if [ "${1:-}" = --publier ]; then PUBLIER_SEUL=1; shift; fi
case "${1:-}" in
  --etat|--acces|--couper-acces|--retirer)
    T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
    grappe_existe || { echo "livraison-applications: grappe $KZ_GRAPPE absente"; exit 1; }
    k3d kubeconfig get "$KZ_GRAPPE" >"$KUBECONFIG" ;;
esac
case "${1:-}" in
  --couper-acces) couper_acces; exit 0 ;;
  --acces) for a in taginy carnet; do kubectl get ns "$a" >/dev/null 2>&1 && acces "$a"; done; exit 0 ;;
  --etat)
    r=0
    for a in taginy carnet; do
      kubectl get ns "$a" >/dev/null 2>&1 || { echo "  🔴 $a : non livrée"; r=1; continue; }
      acces "$a"; smoke "$a" || r=1
      [ "$a" = taginy ] && { controles_taginy || r=1; }
    done
    exit $r ;;
  --retirer)
    a="${2:-}"; [ -n "${PORT[$a]:-}" ] || echec "--retirer taginy|carnet"
    f="$L/acces-$a.pid"; [ -s "$f" ] && { kill -- -"$(cat "$f")" 2>/dev/null; rm -f "$f"; }
    timeout 600 kubectl -n flux-system delete kustomization "application-$a" --wait=true || echec "retrait de $a"
    echo "livraison-applications: $a retirée (sa Kustomization a emporté sa plomberie, sa base et sa pile)"
    exit 0 ;;
  -*) echo "usage : bash harness/livrer-applications.sh [--publier] [taginy] [carnet] | --etat | --acces | --couper-acces | --retirer <app>"; exit 2 ;;
esac
apps=("$@"); [ ${#apps[@]} -gt 0 ] || apps=(taginy carnet)
for a in "${apps[@]}"; do [ -n "${PORT[$a]:-}" ] || echec "application inconnue : $a"; done
for o in k3d kubectl kustomize helm flux sops age-keygen docker curl nc python3 setsid; do command -v "$o" >/dev/null || echec "$o absent"; done

etape "grappe $KZ_GRAPPE (story 4.5)"
debut=$(date +%s)
until grappe_existe; do
  [ $(( $(date +%s) - debut )) -lt "${KZ_ATTENTE_GRAPPE:-0}" ] || echec "grappe $KZ_GRAPPE absente (k3d cluster list) : livrée par la story 4.5 (harness/livrer-local.sh)"
  echo "  [attente-grappe] $KZ_GRAPPE absente, nouvel essai dans 60 s"; sleep 60
done
k3d kubeconfig get "$KZ_GRAPPE" >"$KUBECONFIG" || echec "kubeconfig de $KZ_GRAPPE"
kubectl wait --for=condition=Ready node --all --timeout=120s >/dev/null || echec "nœud de $KZ_GRAPPE non prêt (grappe arrêtée ?)"
debut=$(date +%s)
until kubectl -n flux-system wait kustomization techniques briques-zone-1 --for=condition=Ready --timeout=30s >/dev/null 2>&1; do
  [ $(( $(date +%s) - debut )) -lt 1800 ] || echec "les Kustomizations techniques et briques-zone-1 ne sont pas prêtes après 30 minutes"
  echo "  [attente-briques] CNPG et Garage pas encore prêts"; sleep 30
done
echo "  grappe prête : opérateur CNPG et briques de la zone 1 (Garage) en place"

# L5-5 : une source épinglée par une demande consentie n'est jamais levée par le harnais. Sans cette
# garde, l'amorce remettrait « dev » en gardant l'empreinte, et la livraison ne déploierait rien, en
# silence. Publier seul reste permis : c'est le chemin qui précède une demande.
if [ -z "$PUBLIER_SEUL" ]; then
  emp_src="$(kubectl -n flux-system get ocirepository applications -o jsonpath='{.spec.ref.digest}' 2>/dev/null || true)"
  source_epinglee "$emp_src" && echec "la source applications est épinglée par une demande consentie ($emp_src) : le harnais ne lève pas un épinglage ; publier par « bash harness/livrer-applications.sh --publier », puis faire demander et consentir le déploiement (L5-5)"
fi

etape "mémoire : 1,5 Go disponibles par application (${#apps[@]})"
besoin=$((1536 * ${#apps[@]})); debut=$(date +%s)
[ -n "$PUBLIER_SEUL" ] && besoin=0  # publier ne lève rien
until [ "$(free -m | awk '/^Mem:/ {print $7}')" -ge "$besoin" ]; do
  [ $(( $(date +%s) - debut )) -lt "${KZ_ATTENTE_MEMOIRE:-1800}" ] || echec "moins de $besoin Mo disponibles après l'attente (free -m) : livraison reportée"
  echo "  [attente-memoire] $(free -m | awk '/^Mem:/ {print $7}') Mo disponibles, $besoin attendus"; sleep 30
done
echo "  $(free -m | awk '/^Mem:/ {print $7}') Mo disponibles"

T="$(mktemp -d)"; PF=""
trap '[ -n "$PF" ] && kill "$PF" 2>/dev/null; rm -rf "$T"' EXIT

# Sous-réseau de l'instance : la cible `api` et l'origine `poste` de flux.yaml suivent le réseau
# Docker de la grappe (même règle que harness/terrain-lever.sh de la story 4.5, attente-4.5 E-3).
etape "sous-réseau de l'instance"
sr="$(docker network inspect "k3d-$KZ_GRAPPE" --format '{{range .IPAM.Config}}{{.Subnet}}{{end}}' | sed -n -E 's#^([0-9]+\.[0-9]+)\..*#\1#p')"
[ -n "$sr" ] || echec "réseau k3d-$KZ_GRAPPE introuvable"
api_vue="$(kubectl get endpointslice -n default -l kubernetes.io/service-name=kubernetes -o jsonpath='{.items[0].endpoints[0].addresses[0]}')"
mkdir -p "$T/deploiement"; tar -C "$D" --exclude=./poste-k3d/local -cf - . | tar -C "$T/deploiement" -xf -
if [ "$sr" != 172.28 ]; then
  grep -rlF '172.28.0.' "$T/deploiement/plomberie" | xargs -r sed -i "s/172\.28\.0\./$sr.0./g"
fi
api_decl="$(python3 -c 'import yaml,sys; print(yaml.safe_load(open(sys.argv[1]))["cibles"]["api"]["cidr"])' "$T/deploiement/plomberie/flux.yaml")"
echo "  réseau $sr.0.0/16 ; API de la grappe $api_vue, déclarée $api_decl"
[ "$api_vue/32" = "$api_decl" ] || echec "l'API de la grappe ($api_vue) n'est pas la cible déclarée ($api_decl)"
ART="$T/deploiement"

etape "images : construites au commit de chaque application, poussées, empreinte = celle du plancher"
[ -s "$L/images.env" ] || echec "aucune image construite : bash harness/image-applications.sh"
for a in "${apps[@]}"; do
  : >"$T/image-$a.yaml"
  for e in ${IMAGES[$a]}; do
    cle="${e%%:*}"; reste="${e#*:}"; nom="${reste%%:*}"; var="${reste#*:}"
    loc="$(sed -n "s/^$cle=\([^ ]*\) .*/\1/p" "$L/images.env")"; [ -n "$loc" ] || echec "$cle absente de images.env"
    etiq="${loc##*:}"; [ ${#etiq} = 40 ] || echec "$loc : étiquette qui n'est pas un commit de 40 caractères"
    dist="$REG/applications/$nom:$etiq"
    docker tag "$loc" "$dist" && timeout 600 docker push --quiet "$dist" >"$T/push.log" 2>&1 || { cat "$T/push.log"; echec "poussée de $dist"; }
    emp="$(docker image inspect "$dist" --format '{{range .RepoDigests}}{{println .}}{{end}}' | grep "^$REG/" | head -1)"; emp="${emp#*@}"
    [[ "$emp" == sha256:* ]] || echec "empreinte de $dist introuvable"
    epingle="${!var:-}"
    [ "${epingle##*@}" = "$emp" ] || echec "$dist poussée en $emp, mais versions.env ($var) analyse ${epingle##*@} : reconstruire et réépingler"
    printf '%s:\n  image:\n    depot: k3d-%s:%s/applications/%s\n    etiquette: "%s"\n    empreinte: "%s"\n' \
      "$nom" "$KZ_REGISTRE" "$KZ_REGISTRE_PORT" "$nom" "$etiq" "$emp" >>"$T/image-$a.yaml"
    echo "  $nom : $etiq@$emp"
  done
  cp "$T/image-$a.yaml" "$ART/applicatif/applications/$a/poste-k3d-dev/image.yaml"
done

etape "secrets de test (tirés une fois, gardés chiffrés, clé de la zone 1 tenue par Flux)"
pub="$(kubectl -n flux-system get secret sops-age-zone-1 -o jsonpath='{.data.age\.agekey}' | base64 -d | age-keygen -y)" \
  || echec "clé age de la zone 1 (secret flux-system/sops-age-zone-1)"
printf 'creation_rules:\n  - age: %s\n    encrypted_regex: "^(data|stringData)$"\n' "$pub" >"$T/sops.yaml"
for a in "${apps[@]}"; do
  S="$L/secrets-chiffres/$a"
  if [ -d "$S" ]; then echo "  $a : secrets chiffrés de la première livraison repris"; continue; fi
  ( umask 077; python3 "$D/poste-k3d/secrets-applications.py" "$T/clair" "$a" ) || echec "tirage des secrets de $a"
  mkdir -p "$T/chiffres/$a"
  for f in "$T/clair/$a"/*.yaml; do
    sops --config "$T/sops.yaml" --encrypt "$f" >"$T/chiffres/$a/$(basename "$f" .yaml).sops.yaml" || echec "chiffrement SOPS de $(basename "$f")"
  done
  python3 - "$T/clair/$a" "$T/chiffres/$a" <<'PY' || echec "une valeur de secret en clair après chiffrement"
import os, sys, yaml
vals = [v for f in os.listdir(sys.argv[1]) for v in yaml.safe_load(open(os.path.join(sys.argv[1], f)))["stringData"].values() if len(v) > 16]
for f in os.listdir(sys.argv[2]):
    if any(v.encode() in open(os.path.join(sys.argv[2], f), "rb").read() for v in vals):
        sys.exit(f"clair dans {f}")
print(f"  {len(vals)} valeurs tirées, aucune en clair après chiffrement")
PY
  rm -rf "$T/clair"; mkdir -p "$L/secrets-chiffres"; mv "$T/chiffres/$a" "$S"
done
for a in "${apps[@]}"; do
  sd="$ART/applicatif/applications/$a/poste-k3d-dev/secrets-test"
  cp "$L/secrets-chiffres/$a"/*.sops.yaml "$sd/"
  { printf 'apiVersion: kustomize.config.k8s.io/v1beta1\nkind: Kustomization\nresources:\n'
    for f in "$sd"/*.sops.yaml; do echo "- $(basename "$f")"; done; } >"$sd/kustomization.yaml"
done
grep -rl 'AGE-SECRET-KEY\|PRIVATE KEY' "$ART" | grep -q . && echec "une clé privée dans l'artefact"

# Garage : la clé du bucket de Taginy est née hors de Garage (chiffrée ci-dessus) ; on l'importe et on
# crée le bucket AVANT le démarrage de l'API (sinon Taginy se replie en silence sur le disque local).
garage_admin() { curl -s -f --max-time 20 -K "$T/garage-admin.curl" -H 'Content-Type: application/json' "http://127.0.0.1:13913/v2/$1" "${@:2}"; }
if printf '%s\n' "${apps[@]}" | grep -qx taginy; then
  etape "Garage : bucket taginy-fichiers, clé propre (importée, jamais créée par Garage)"
  kubectl -n donnees port-forward pod/garage-0 13913:3903 >"$T/pf-garage.log" 2>&1 & PF=$!
  timeout 30 bash -c 'until nc -z 127.0.0.1 13913 2>/dev/null; do sleep 1; done' || echec "port-forward de Garage"
  ( umask 077; printf 'header = "Authorization: Bearer %s"\n' "$(kubectl -n donnees get secret garage-admin -o jsonpath='{.data.jeton}' | base64 -d)" >"$T/garage-admin.curl" )
  cle="$(kubectl -n flux-system get secret sops-age-zone-1 -o jsonpath='{.data.age\.agekey}' | base64 -d \
        | SOPS_AGE_KEY_FILE=/dev/stdin sops --decrypt "$L/secrets-chiffres/taginy/taginy-s3.sops.yaml" \
        | python3 -c 'import yaml,sys; d=yaml.safe_load(sys.stdin)["stringData"]; print(d["ACCESS_KEY_ID"], d["ACCESS_SECRET_KEY"])')" \
    || echec "lecture de la clé du bucket de Taginy"
  id="${cle%% *}"
  if ! garage_admin "GetKeyInfo?id=$id" >/dev/null 2>&1; then
    python3 -c 'import json,sys; i,k=sys.argv[1].split(); print(json.dumps({"accessKeyId":i,"secretAccessKey":k,"name":"cle-taginy-fichiers"}))' "$cle" \
      | garage_admin ImportKey --data-binary @- >/dev/null || echec "import de la clé du bucket de Taginy"
  fi
  unset cle
  bid="$(garage_admin "GetBucketInfo?globalAlias=taginy-fichiers" 2>/dev/null | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])' 2>/dev/null)" \
    || bid="$(printf '{"globalAlias":"taginy-fichiers"}' | garage_admin CreateBucket --data-binary @- | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])')" \
    || echec "création du bucket taginy-fichiers"
  printf '{"bucketId":"%s","accessKeyId":"%s","permissions":{"read":true,"write":true,"owner":false}}' "$bid" "$id" \
    | garage_admin AllowBucketKey --data-binary @- >/dev/null || echec "droit de la clé sur taginy-fichiers"
  kill "$PF" 2>/dev/null; PF=""; rm -f "$T/garage-admin.curl"
  echo "  bucket taginy-fichiers ($bid) : lecture et écriture pour sa seule clé"
fi

etape "charts des piles d'application et artefact OCI au registre local"
rev="$(git -C "$KZ_RACINE" branch --show-current)@sha1:$(git -C "$KZ_RACINE" rev-parse HEAD)"
[ -z "$(git -C "$KZ_RACINE" status --porcelain -- deploiement)" ] || rev="$rev-modifie"
[ -n "$PUBLIER_SEUL" ] && ! etiquette_commit "$rev" >/dev/null && echec "--publier : deploiement/ modifié ($rev), aucun commit à publier"
mkdir -p "$T/pile"; cp -r "$ART/applicatif" "$T/pile/"
for c in "$T"/pile/applicatif/applications/*/*/Chart.yaml; do helm dependency build "$(dirname "$c")" >/dev/null 2>&1 || echec "dépendances de $(dirname "$c")"; done
for a in "${apps[@]}"; do
  # Une version de pile par commit (E-12, fiche n° 2) : la HelmRelease de l'artefact l'épingle exactement.
  base="$(sed -n 's/^version: *//p' "$T/pile/applicatif/piles/$a/Chart.yaml")"
  v="$(version_pile "$base" "$rev")"
  hr="$ART/applicatif/applications/$a/poste-k3d-dev/$a.yaml"
  [ "$(grep -c "^      version: $base\$" "$hr")" = 1 ] || echec "HelmRelease de $a : une ligne « version: $base » attendue sous chart.spec"
  sed -i "s/^      version: $base\$/      version: $v/" "$hr"
  helm dependency build "$T/pile/applicatif/piles/$a" >/dev/null 2>&1 || echec "dépendances de pile-$a"
  helm package "$T/pile/applicatif/piles/$a" --version "$v" -d "$T/pile" >/dev/null || echec "empaquetage de pile-$a"
  timeout 120 helm push "$T/pile/pile-$a-$v.tgz" "oci://$REG/applications/charts" --plain-http >/dev/null 2>&1 || echec "poussée de pile-$a"
  echo "  pile-$a $v : empaquetée depuis la branche, poussée, épinglée par la HelmRelease de l'artefact"
done
rm -rf "$ART/poste-k3d/local"
KZ_PUBLIER_SANS_DEV="$PUBLIER_SEUL" publier_artefact "oci://$REG/kongruenz/applications" "$ART" "$KZ_GRAPPE" "$rev" \
  >"$T/push.log" 2>&1 || { cat "$T/push.log"; echec "poussée de l'artefact"; }
if [ -n "$PUBLIER_SEUL" ]; then
  echo "  artefact kongruenz/applications:$(etiquette_commit "$rev") ($rev) ; « dev » et la grappe inchangés"
  echo ""
  echo "livraison-applications: 🟢 publiées sans déploiement (${apps[*]}) : l'exécutant de Sluis déploie ce commit après consentement"
  exit 0
fi
echo "  artefact kongruenz/applications:dev ($rev), étiquette du commit : $(etiquette_commit "$rev" || echo aucune)"

etape "Flux : sources et Kustomizations des applications"
kustomize build "$D/poste-k3d/flux-applications" | sed "s|k3d-kongruenz-registre:5000|k3d-$KZ_REGISTRE:5000|g" >"$T/amorce.yaml"
# Seules les Kustomizations des applications livrées ici sont appliquées.
python3 - "$T/amorce.yaml" "${apps[@]}" <<'PY' | kubectl apply -f - >/dev/null || echec "amorce Flux des applications"
import sys, yaml
garder = {f"application-{a}" for a in sys.argv[2:]}
docs = [d for d in yaml.safe_load_all(open(sys.argv[1])) if d and (d["kind"] != "Kustomization" or d["metadata"]["name"] in garder)]
print(yaml.safe_dump_all(docs, sort_keys=False))
PY
timeout 120 flux reconcile source oci applications -n flux-system >/dev/null 2>&1 || true
for a in "${apps[@]}"; do
  timeout 120 flux reconcile kustomization "application-$a" -n flux-system >/dev/null 2>&1 || true
done
for a in "${apps[@]}"; do
  echo "  attente de application-$a (base CNPG, secrets, pile ; jusqu'à 20 min)"
  kubectl -n flux-system wait kustomization "application-$a" --for=condition=Ready --timeout=1200s >/dev/null \
    || { kubectl -n flux-system get kustomization "application-$a"; kubectl -n "$a" get pods,cluster,helmrelease 2>&1 | tail -15; echec "application-$a non prête"; }
  kubectl -n "$a" wait helmrelease "$a" --for=condition=Ready --timeout=600s >/dev/null || echec "HelmRelease $a non prête"
  # Le pod tourne l'empreinte poussée (aucun repli sur une étiquette mobile).
  for e in ${IMAGES[$a]}; do
    reste="${e#*:}"; nom="${reste%%:*}"
    vu="$(kubectl -n "$a" get pod -l "app.kubernetes.io/name=$nom" -o jsonpath='{.items[0].status.containerStatuses[0].imageID}')"
    attendu="$(python3 -c 'import yaml,sys; print(yaml.safe_load(open(sys.argv[1]))[sys.argv[2]]["image"]["empreinte"])' "$T/image-$a.yaml" "$nom")"
    [ "${vu##*@}" = "$attendu" ] || echec "$nom tourne ${vu##*@}, empreinte poussée $attendu"
    echo "  $nom : le pod tourne l'empreinte poussée"
  done
done

etape "accès du poste et smoke"
r=0
for a in "${apps[@]}"; do acces "$a"; smoke "$a" || r=1; done
if printf '%s\n' "${apps[@]}" | grep -qx taginy; then controles_taginy || r=1; fi
if printf '%s\n' "${apps[@]}" | grep -qx carnet; then
  # Établissement de démonstration « pilote », comme docker/demarrer.sh de Carnet (données fictives).
  ( umask 077; printf 'header = "Authorization: Bearer %s"\n' "$(kubectl -n carnet get secret carnet-secrets -o jsonpath='{.data.RMM_SUPERVISEUR_JETON}' | base64 -d)" >"$T/sup.curl" )
  c="$(curl -s -o /dev/null -w '%{http_code}' --max-time 20 -K "$T/sup.curl" -X POST "http://127.0.0.1:${PORT[carnet]}/api/v1/etablissements" \
    -H 'Content-Type: application/json' -d '{"slug": "pilote", "nom": "Résidence de démonstration",
       "adresse": {"ligne1": "1 rue de l'"'"'Exemple", "code_postal": "83400", "ville": "Hyères"},
       "gestionnaire": "Gestionnaire fictif", "categorie": "residence_autonomie",
       "direction": {"nom": "Exemple", "prenom": "Claire", "courriel": "direction@exemple.fr"}}')"
  rm -f "$T/sup.curl"
  case "$c" in 201) echo "  🟢 carnet : établissement de démonstration « pilote » créé" ;;
               409) echo "  🟢 carnet : établissement de démonstration « pilote » déjà présent" ;;
               *) echo "  🔴 carnet : création de l'établissement de démonstration → HTTP $c"; r=1 ;; esac
fi

etape "mémoire"
free -m | awk '/^Mem:/ {print "  poste : " $3 " Mo utilisés, " $7 " Mo disponibles"}'
docker stats --no-stream --format '  nœud {{.Name}} : {{.MemUsage}}' "k3d-$KZ_GRAPPE-server-0" 2>/dev/null
docker exec "k3d-$KZ_GRAPPE-server-0" crictl stats -o json 2>/dev/null | python3 -c '
import json, sys
d = json.load(sys.stdin)
for s in d.get("stats", []):
    l = s["attributes"]["labels"]; ns = l.get("io.kubernetes.pod.namespace")
    if ns in ("taginy", "carnet"):
        nom = l.get("io.kubernetes.container.name"); mo = int(((s.get("memory") or {}).get("workingSetBytes") or {}).get("value", 0)) // 2**20
        if mo: print(f"  {ns}/{nom} : {mo} Mo (ensemble de travail)")' || true

echo ""
[ "$r" = 0 ] || echec "smoke rouge (voir ci-dessus)"
echo "livraison-applications: 🟢 livrées et LAISSÉES LEVÉES dans $KZ_GRAPPE"
for a in "${apps[@]}"; do echo "  $a : http://127.0.0.1:${PORT[$a]}"; done
echo "  état : bash harness/livrer-applications.sh --etat ; couper les accès : --couper-acces ; retirer : --retirer <app>"
