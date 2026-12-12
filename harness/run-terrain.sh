#!/usr/bin/env bash
# Gate `terrain` (story 4.1, DoD 3), lourd : lève le substrat poste-k3d × dev, prouve le refus par
# défaut sur un vrai contrôleur de politiques, puis détruit la grappe.
#   1. grappe k3d (un serveur, registre local, sans traefik) et ses espaces de noms seuls ;
#   2. sondes serveurs aux étiquettes de flux.yaml, écoutant sur tous les ports des flux ;
#   3. TÉMOIN sans politique : tout doit passer, Internet compris (sinon un refus ne prouve rien) ;
#      l'adresse source du poste vue par les pods y est constatée ;
#   4. plomberie complète appliquée, attente bornée que le contrôleur l'applique ;
#   5. AVEC politiques : seuls les flux déclarés passent, le DNS interne passe, Internet échoue, et
#      depuis le poste (en HTTP) seuls les NodePort déclarés répondent ;
#   6. mémoire mesurée (free -m, docker stats) ;
# puis la story 4.3, sur la même grappe, sondes retirées :
#   7. Flux installé ; secrets d'amorçage tirés au hasard, chiffrés par SOPS vers la clé age de test
#      de la zone 2 (locale, ignorée par git) ; artefact OCI de deploiement/ et charts officiels
#      (empreintes de versions.env) poussés au registre local ; une Kustomization par zone ;
#   8. OpenBao : premier démarrage à vide, initialisation et descellement par
#      harness/deverrouiller-openbao.sh ; transit, clé ed25519 non exportable ; instantané ;
#      redémarrage → scellé → déverrouillé → la signature d'avant se vérifie encore ;
#   9. Keycloak par l'opérateur, base propre (CNPG), royaume de test : jetons mesurés à 300 s ;
#  10. exposition au poste par les seuls Services déclarés ; un manifeste invalide ne fait tomber que
#      sa Kustomization ; mémoire par conteneur ; grappe et registre détruits (trap), eux seuls ;
# la story 4.4 (Garage, base de l'OS et son archive) puis la story 4.5 : image de l'OS construite
# depuis les fichiers suivis, poussée, déployée par Flux à son empreinte, rejouée par son port
# déclaré (santé, refus de jetons sans écho), latence et mémoire mesurées.
# La levée (grappe, Flux, secrets, artefact, charts, image) est commune avec la livraison locale :
# harness/terrain-lever.sh.
# Les sondes portent les étiquettes déclarées, pas les vraies briques : elles prouvent les politiques.
# Ne touche à aucun autre conteneur. KZ_TERRAIN_GARDER=1 garde la grappe pour l'enquête.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
# Le gate se verrouille lui-même (verrou commun, priorité basse) : ne pas l'envelopper dans `lourd`.
if [ -z "${KZ_TERRAIN_VERROUILLE:-}" ]; then
  export KZ_TERRAIN_VERROUILLE=1; mkdir -p "$(dirname "$KZ_VERROU")"
  verrouille nice -n 19 bash "${BASH_SOURCE[0]}" "$@"; exit $?
fi
D="$KZ_RACINE/deploiement"; P="$D/plomberie"; FLUX="$P/flux.yaml"; S="$D/poste-k3d/sondes.py"
source "$D/versions.env"
# Instance du gate : noms et ports par défaut de harness/terrain-lever.sh (levée commune avec la
# livraison locale, harness/livrer-local.sh). L'environnement ne les change pas ici.
unset KZ_GRAPPE KZ_REGISTRE KZ_REGISTRE_PORT KZ_PORTS_HOTE
source "$KZ_RACINE/harness/terrain-lever.sh"
GRAPPE="$KZ_GRAPPE"; REGISTRE="$KZ_REGISTRE"
L="$KZ_RACINE/deploiement/poste-k3d/local"
R="$KZ_RACINE/harness/rapports/terrain"; mkdir -p "$R"
T="$(mktemp -d)"; export KUBECONFIG="$T/kubeconfig"
for o in k3d kubectl kustomize docker python3 flux helm sops age age-keygen curl nc; do command -v "$o" >/dev/null || { echo "terrain: 🔴 $o absent"; exit 1; }; done

menage() {
  rm -rf "$T/clair"  # valeurs de test en clair : jamais gardées, même grappe gardée pour l'enquête
  if [ -n "${KZ_TERRAIN_GARDER:-}" ]; then echo "grappe gardée : KUBECONFIG=$KUBECONFIG"; return; fi
  k3d cluster delete "$GRAPPE" >/dev/null 2>&1
  k3d registry delete "k3d-$REGISTRE" >/dev/null 2>&1
  # Le réseau Docker de la grappe survit si le registre y était encore attaché : il est à nous
  # (nommé d'après la grappe) et vide, on le retire, sinon la levée suivante reprendrait son adresse.
  docker network rm "k3d-$GRAPPE" >/dev/null 2>&1
  rm -rf "$T"
}
trap menage EXIT
echec() { echo "terrain: 🔴 $*"; exit 1; }
# Sous-réseau de l'instance : celui du dépôt s'il est libre, sinon une copie rendue (E-3).
instance_deploiement; S="$D/poste-k3d/sondes.py"

etape "ports et noms libres"
ports_libres
grappe_existe "$GRAPPE" && echec "une grappe $GRAPPE existe déjà (reste d'une session ? k3d cluster delete $GRAPPE)"

lever_grappe

etape "espaces de noms de chaque zone (poste-k3d × dev), sans politique"
for z in "$P"/environnements/dev/poste-k3d/zone-*; do kustomize build "$z"; echo "---"; done >"$T/plomberie.yaml"
python3 "$S" espaces "$T/plomberie.yaml" | kubectl apply -f - >/dev/null || echec "espaces"
python3 "$S" techniques "$FLUX" | kubectl apply -f - >/dev/null || echec "espaces techniques"

etape "sondes serveurs ($SONDE_IMAGE)"
python3 "$S" serveurs "$FLUX" "$SONDE_IMAGE" | kubectl apply -f - >/dev/null || echec "sondes serveurs refusées (Pod Security ?)"
kubectl wait --for=condition=Ready pod -A -l kongruenz.coop/sonde=serveur --timeout=240s >/dev/null || { kubectl get pods -A -o wide; echec "sondes non prêtes"; }
kubectl get pods -A -l kongruenz.coop/sonde=serveur -o json >"$T/pods.json"

# poste <phase> : chaque NodePort de `sondes.py poste`, depuis l'hôte, en HTTP (délai 5 s).
poste() {
  : >"$T/poste-$1.txt"
  python3 "$S" poste "$FLUX" | while read -r nom port declare; do
    # Une réponse HTTP (même 404) prouve le passage ; `nc -z` ne prouve rien ici : le mandataire de
    # Docker accepte toute connexion sur un port publié de 127.0.0.1, même sans rien derrière.
    # Jusqu'à 15 s d'essais : juste après le départ des pods, le NodePort n'est pas encore câblé
    # (constaté : un essai immédiat sans réponse, puis 404 quelques secondes après).
    r=ECHEC
    for _ in 1 2 3 4 5; do
      if [ "$(curl -s -o /dev/null -w '%{http_code}' --max-time 3 "http://127.0.0.1:$port/" 2>/dev/null)" != 000 ]; then r=OK; break; fi
      sleep 1
    done
    echo "$nom $port $declare $r" >>"$T/poste-$1.txt"
  done
}
# sonder <phase> : un Job par pod déclaré ; journaux concaténés dans $T/<phase>.txt.
sonder() {
  python3 "$S" clients "$FLUX" "$SONDE_IMAGE" "$T/pods.json" "$1" | kubectl apply -f - >/dev/null || echec "Jobs $1"
  kubectl wait --for=condition=Complete job -A -l "kongruenz.coop/phase=$1" --timeout=300s >/dev/null \
    || { kubectl get jobs,pods -A; echec "Jobs $1 non terminés en 300 s"; }
  : >"$T/$1.txt"
  for j in $(kubectl get jobs -A -o jsonpath='{range .items[*]}{.metadata.namespace}/{.metadata.name}{"\n"}{end}' | grep "/client-$1-"); do
    kubectl -n "${j%%/*}" logs "job/${j##*/}" >>"$T/$1.txt" 2>&1
    grep -q FIN-SONDE "$T/$1.txt" || echec "Job $j sans fin de sonde"
  done
  cp "$T/$1.txt" "$T/poste-$1.txt" "$R/"
}

etape "témoin, sans politique : tout doit passer"
poste temoin
sonder temoin
python3 "$S" juger "$FLUX" temoin "$T/temoin.txt" "$T/poste-temoin.txt" | tee "$R/verdict-temoin.txt"
[ "${PIPESTATUS[0]}" -eq 0 ] || echec "témoin non conforme : un refus avec politiques ne prouverait rien"
# Adresse source du poste vue par le pod (requête HTTP sur le NodePort de l'OS) :
cible="$(python3 "$S" poste "$FLUX" | awk '$3=="declare" {print $1, $2; exit}')"
timeout 5 wget -q -O /dev/null "http://127.0.0.1:${cible#* }/" 2>/dev/null
ns_pod="$(python3 -c 'import json,sys; i=[x for x in json.load(open(sys.argv[1]))["items"] if x["metadata"]["labels"]["kongruenz.coop/pod"]==sys.argv[2]][0]; print(i["metadata"]["namespace"], i["metadata"]["name"])' "$T/pods.json" "${cible%% *}")"
vu="$(kubectl -n "${ns_pod%% *}" logs "${ns_pod#* }" | grep -o '^\[[^]]*\]' | tail -1 | sed -e 's/^\[//' -e 's/\]$//' -e 's/^::ffff://' -e 's/:[0-9]*$//')"
declare_cidr="$(python3 -c 'import yaml,sys; print(yaml.safe_load(open(sys.argv[1]))["origines"]["poste"]["cidr"])' "$FLUX")"
echo "  adresse du poste vue par le pod : ${vu:-inconnue} ; déclarée : $declare_cidr" | tee "$R/adresse-poste.txt"
[ "${vu:-inconnue}/32" = "$declare_cidr" ] || echec "le poste arrive avec l'adresse ${vu:-inconnue}, la déclaration dit $declare_cidr"

etape "plomberie complète (poste-k3d × dev, toutes les zones)"
kubectl apply -f "$T/plomberie.yaml" >/dev/null || echec "plomberie refusée"
kubectl get networkpolicy -A --no-headers | wc -l | sed 's/^/  politiques appliquées : /'
# Attente bornée : un flux non déclaré (premier couple de la matrice) doit cesser de passer.
read -r s_ns s_pod s_ip s_port < <(python3 "$S" sentinelle "$FLUX" "$T/pods.json")
echo "  sentinelle : $s_pod ($s_ns) → $s_ip:$s_port, non déclaré"
debut=$(date +%s)
timeout 120 bash -c "while kubectl -n $s_ns exec $s_pod -- nc -z -w 2 $s_ip $s_port 2>/dev/null; do sleep 2; done" \
  || echec "le contrôleur n'a pas appliqué les politiques en 120 s (k3s sous k3d : arrêt à noter, pas de Calico ni Cilium)"
echo "  politiques effectives après $(( $(date +%s) - debut )) s"

etape "avec politiques : seuls les flux déclarés passent"
poste politiques
sonder politiques
python3 "$S" juger "$FLUX" politiques "$T/politiques.txt" "$T/poste-politiques.txt" | tee "$R/verdict-politiques.txt"
verdict=${PIPESTATUS[0]}

[ "$verdict" -eq 0 ] || echec "un flux ne se comporte pas comme déclaré (rapports : $R)"

etape "mémoire (sondes seules)"
{ echo "# $(date -Iseconds) — poste-k3d × dev, sondes seules"; free -m
  docker stats --no-stream --format '{{.Name}}\t{{.MemUsage}}\t{{.CPUPerc}}' $(docker ps --format '{{.Names}}' | grep -E "^k3d-($GRAPPE|$REGISTRE)") ; } | tee "$R/memoire.txt"

# ------------------------------------------------------------------------------------------------
# Story 4.3 : briques de confiance par Flux, depuis le registre local.
# ------------------------------------------------------------------------------------------------
etape "fin des sondes"
kubectl delete job,pod,service -A -l kongruenz.coop/phase --wait=false >/dev/null 2>&1
kubectl delete pod,service -A -l kongruenz.coop/sonde --wait=true --timeout=120s >/dev/null 2>&1
kubectl delete job -A -l kongruenz.coop/phase --wait=true --timeout=120s >/dev/null 2>&1
ressources

installer_flux

etape "secrets d'amorçage : tirés au hasard, chiffrés par SOPS vers la clé age de test de leur zone"
cles_age
CLE="$L/cle-age-test-zone-2.txt"
secrets_chiffres "$T/secrets"

etape "charts officiels et pile de la tranche au registre local"
pousser_charts
pousser_image_os
pousser_artefact "$T/secrets"

etape "amorce Flux : une Kustomization par zone, secrets déchiffrés par Flux"
amorcer_flux
attendre_ks 600s plomberie-zone-1 plomberie-zone-2 techniques secrets-zone-1 secrets-zone-2
# Flux a déchiffré : la valeur du secret dans la grappe a l'empreinte de la valeur tirée.
while read -r ns nom cle emp; do
  v="$(kubectl -n "$ns" get secret "$nom" -o jsonpath="{.data.$cle}" | base64 -d | sha256sum | cut -d' ' -f1)"
  [ "$v" = "$emp" ] || echec "secret $ns/$nom ($cle) : déchiffré par Flux ≠ valeur tirée"
done <"$T/empreintes.txt"
echo "  $(wc -l <"$T/empreintes.txt") valeurs déchiffrées par Flux, égales aux valeurs tirées"

etape "OpenBao : premier démarrage à vide, initialisation et descellement de test"
timeout 900 bash -c 'until kubectl -n confiance get pod openbao-0 >/dev/null 2>&1; do sleep 5; done' || echec "pod openbao-0 absent"
kubectl -n confiance wait --for=jsonpath='{.status.phase}'=Running pod/openbao-0 --timeout=600s >/dev/null || echec "OpenBao ne démarre pas"
timeout 120 bash -c 'until kubectl -n confiance exec openbao-0 -- bao status >/dev/null 2>&1; [ $? -eq 2 ]; do sleep 3; done' \
  || echec "OpenBao ne répond pas scellé"
rm -f "$L/parts-openbao.age"
KZ_LOCAL="$L" bash "$KZ_RACINE/harness/deverrouiller-openbao.sh" --initialiser || echec "initialisation ou descellement"

etape "OpenBao : transit, clé ed25519 non exportable"
bao_racine "bao secrets enable transit" >/dev/null || echec "moteur transit"
bao_racine "bao write -f transit/keys/signature-audit type=ed25519 exportable=false" >/dev/null || echec "clé de transit"
bao_racine "bao read -format=json transit/keys/signature-audit" \
  | python3 -c 'import json,sys; d=json.load(sys.stdin)["data"]; assert d["type"]=="ed25519" and d["exportable"] is False, d; print("  clé signature-audit : ed25519, exportable=false")' \
  || echec "clé de transit : type ou exportabilité"
if bao_racine "bao read transit/export/signing-key/signature-audit" >/dev/null 2>&1; then echec "la clé de transit s'exporte"; fi
echo "  export de la clé : refusé"
entree="$(printf 'entree-audit-essai-4.3' | base64)"
sig="$(bao_racine "bao write -field=signature transit/sign/signature-audit input=$entree")" || echec "signature"
[ "$(bao_racine "bao write -field=valid transit/verify/signature-audit input=$entree signature=$sig")" = true ] || echec "vérification"
echo "  signature et vérification : OK"

etape "OpenBao : instantané après création de la clé"
bao_racine "bao operator raft snapshot save /tmp/instantane.snap" >/dev/null || echec "instantané"
kubectl -n confiance exec openbao-0 -- cat /tmp/instantane.snap >"$T/instantane-openbao.snap"
kubectl -n confiance exec openbao-0 -- rm -f /tmp/instantane.snap
[ -s "$T/instantane-openbao.snap" ] || echec "instantané vide"
echo "  instantané : $(stat -c %s "$T/instantane-openbao.snap") octets (déposé plus bas dans le bucket « sauvegardes de la confiance » ; restauration : story 4.6)"

etape "OpenBao : redémarrage → scellé → déverrouillé par script → la clé de transit a survécu"
kubectl -n confiance delete pod openbao-0 --wait=true --timeout=120s >/dev/null
timeout 300 bash -c 'until kubectl -n confiance get pod openbao-0 -o jsonpath="{.status.phase}" 2>/dev/null | grep -q Running; do sleep 3; done' \
  || echec "OpenBao ne redémarre pas"
timeout 120 bash -c 'until kubectl -n confiance exec openbao-0 -- bao status >/dev/null 2>&1; [ $? -eq 2 ]; do sleep 3; done' \
  || echec "OpenBao redémarré n'est pas scellé"
echo "  redémarré : scellé"
KZ_LOCAL="$L" bash "$KZ_RACINE/harness/deverrouiller-openbao.sh" || echec "déverrouillage après redémarrage"
[ "$(bao_racine "bao write -field=valid transit/verify/signature-audit input=$entree signature=$sig")" = true ] \
  || echec "la signature d'avant le redémarrage ne se vérifie plus : clé perdue"
echo "  signature d'avant le redémarrage : toujours vérifiée (stockage persistant)"

etape "Keycloak : opérateur, base propre, royaume de test"
attendre_keycloak
jeton() {  # <client> <données…> : imprime exp − iat du jeton d'accès, ou ECHEC
  curl -s --max-time 20 "http://127.0.0.1:30080/realms/kongruenz-essai/protocol/openid-connect/token" -d "client_id=$1" "${@:2}" \
    | python3 -c 'import json,sys,base64
d=json.load(sys.stdin); t=d.get("access_token")
if not t: print("ECHEC"); sys.exit()
p=t.split(".")[1]; p+="="*(-len(p)%4); c=json.loads(base64.urlsafe_b64decode(p)); print(c["exp"]-c["iat"])'
}
lire() { lire_royaume "$1"; }
d1="$(jeton os-personne -d grant_type=password -d username=personne-fictive-1 --data-urlencode "password@"<(lire mot-de-passe-personne-1))"  # gitleaks:allow (compte fictif du royaume de test ; le mot de passe est lu du secret déchiffré)
d2="$(jeton os-agent -d grant_type=client_credentials --data-urlencode "client_secret@"<(lire secret-agent))"
d3="$(jeton os-agent -d grant_type=client_credentials -d client_secret=faux)"
echo "  durée de vie mesurée (exp − iat) : personne ${d1} s ; agent ${d2} s ; agent au faux secret : ${d3}" | tee "$R/jetons.txt"
[ "$d1" = 300 ] && [ "$d2" = 300 ] || echec "durée de vie des jetons ≠ 300 s"
[ "$d3" = ECHEC ] || echec "un faux secret d'agent obtient un jeton"

# ------------------------------------------------------------------------------------------------
# Story 4.4 : briques de données, Garage (quatre buckets séparés) et archive continue de la base.
# ------------------------------------------------------------------------------------------------
etape "Garage et base de l'OS par Flux (zone 1)"
attendre_ks 1200s secrets-zone-1 briques-zone-1
kubectl -n donnees rollout status statefulset/garage --timeout=300s >/dev/null || echec "Garage non prêt"
kubectl -n donnees wait cluster/os-pg --for=condition=Ready --timeout=900s >/dev/null || echec "os-pg non prête"
echo "  Garage prêt ; os-pg prête"
# Accès depuis le poste par port-forward (harness/terrain-lever.sh : garage_ouvrir, admin, s3).
garage_ouvrir
trap 'garage_fermer; menage' EXIT
garage_buckets

etape "@security : un bucket n'est pas lisible avec les identifiants d'un autre"
for paire in "fichiers archives-base" "archives-base preuves" "preuves sauvegardes-confiance" "sauvegardes-confiance fichiers"; do
  set -- $paire
  c="$(s3 "$1" GET "$2?list-type=2")"; [ "$c" = 403 ] || echec "la clé de $1 lit le bucket $2 (HTTP $c)"
  c="$(s3 "$2" GET "$2?list-type=2")"; [ "$c" = 200 ] || echec "la clé de $2 ne lit pas son propre bucket (HTTP $c)"
  echo "  clé de $1 sur $2 : refusée (403) ; clé de $2 sur $2 : 200"
done

etape "@happy : la base archive vers son bucket"
psql_os() { kubectl -n donnees exec os-pg-1 -c postgres -- psql -U postgres -d kongruenz -tAc "$1"; }
archive_ok() {  # attend qu'un segment donné (ou plus récent) soit archivé, sans échec plus récent
  timeout "$2" bash -c "until [ \"\$(kubectl -n donnees exec os-pg-1 -c postgres -- psql -U postgres -tAc \"select coalesce(last_archived_wal,'') >= '$1' from pg_stat_archiver\")\" = t ]; do sleep 5; done"
}
psql_os "create table if not exists essai_archive (n int); insert into essai_archive select generate_series(1,1000);" >/dev/null
w="$(psql_os "select pg_walfile_name(pg_current_wal_lsn())")"; psql_os "select pg_switch_wal()" >/dev/null
archive_ok "$w" 300 || { psql_os "select * from pg_stat_archiver"; echec "le segment $w n'est pas archivé"; }
n="$(s3 archives-base GET "archives-base?list-type=2&prefix=os-pg/wals/")"; [ "$n" = 200 ] || echec "liste de l'archive (HTTP $n)"
grep -q "<Key>os-pg/wals/" "$T/s3.out" || echec "aucun segment dans le bucket archives-base"
echo "  segment $w archivé ; $(grep -o '<Key>os-pg/wals/[^<]*' "$T/s3.out" | wc -l) objet(s) sous os-pg/wals/ dans archives-base"
kubectl apply -f - >/dev/null <<'BK' || echec "sauvegarde de base"
apiVersion: postgresql.cnpg.io/v1
kind: Backup
metadata:
  name: os-pg-essai
  namespace: donnees
spec:
  cluster:
    name: os-pg
  method: barmanObjectStore
BK
timeout 600 bash -c 'while :; do
  ph="$(kubectl -n donnees get backup os-pg-essai -o jsonpath="{.status.phase}")"
  case "$ph" in completed) exit 0 ;; failed) exit 1 ;; esac; sleep 5
done' \
  || { kubectl -n donnees get backup os-pg-essai -o yaml | tail -20; echec "sauvegarde de base non terminée"; }
echo "  sauvegarde de base : terminée"

etape "@edge : Garage arrêté pendant l'archivage, puis revenu"
# Garage arrêté (zéro réplique) le temps qu'une tentative d'archive échoue réellement ; un simple
# redémarrage du pod peut revenir avant la tentative et ne prouverait rien (constaté).
avant="$(psql_os "select failed_count from pg_stat_archiver")"
kubectl -n donnees scale statefulset garage --replicas=0 >/dev/null || echec "arrêt de Garage"
kubectl -n donnees wait --for=delete pod/garage-0 --timeout=120s >/dev/null || echec "Garage ne s'arrête pas"
psql_os "insert into essai_archive select generate_series(1,1000);" >/dev/null
w="$(psql_os "select pg_walfile_name(pg_current_wal_lsn())")"; psql_os "select pg_switch_wal()" >/dev/null
timeout 180 bash -c "until [ \"\$(kubectl -n donnees exec os-pg-1 -c postgres -- psql -U postgres -tAc \"select failed_count > $avant from pg_stat_archiver\")\" = t ]; do sleep 5; done" \
  || echec "Garage arrêté, aucune tentative d'archive n'a échoué : le test ne prouverait rien"
echo "  segment $w basculé, Garage arrêté : $(psql_os "select failed_count - $avant from pg_stat_archiver") tentative(s) échouée(s)"
kubectl -n donnees scale statefulset garage --replicas=1 >/dev/null || echec "retour de Garage"
kubectl -n donnees rollout status statefulset/garage --timeout=300s >/dev/null || echec "Garage ne revient pas"
garage_ouvrir
archive_ok "$w" 600 || { psql_os "select * from pg_stat_archiver"; echec "après le redémarrage de Garage, $w n'est pas archivé"; }
echo "  Garage revenu : $w archivé, reprise par PostgreSQL sans intervention"

etape "@negative : identifiants d'archive faux → échec explicite"
# Constaté (2026-12-12) : l'instance garde les identifiants lus à son démarrage ; un secret changé
# à chaud ne change rien à l'archive tant que le pod n'est pas redémarré. Le test redémarre donc
# l'instance après le changement, et de même au rétablissement.
redemarrer_os_pg() {
  kubectl -n donnees delete pod os-pg-1 >/dev/null
  timeout 300 bash -c 'until kubectl -n donnees wait cluster/os-pg --for=condition=Ready --timeout=10s >/dev/null 2>&1 \
    && kubectl -n donnees exec os-pg-1 -c postgres -- true 2>/dev/null; do sleep 5; done' || echec "os-pg ne revient pas"
}
flux suspend kustomization secrets-zone-1 >/dev/null 2>&1 || echec "suspension de secrets-zone-1"
kubectl -n donnees patch secret os-pg-archive --type merge -p '{"stringData":{"ACCESS_SECRET_KEY":"0000000000000000000000000000000000000000000000000000000000000000"}}' >/dev/null
redemarrer_os_pg
avant="$(psql_os "select failed_count from pg_stat_archiver")"
psql_os "insert into essai_archive select generate_series(1,1000);" >/dev/null
w="$(psql_os "select pg_walfile_name(pg_current_wal_lsn())")"; psql_os "select pg_switch_wal()" >/dev/null
timeout 300 bash -c "until [ \"\$(kubectl -n donnees exec os-pg-1 -c postgres -- psql -U postgres -tAc \"select failed_count > $avant and last_failed_wal is not null from pg_stat_archiver\")\" = t ]; do sleep 5; done" \
  || { psql_os "select * from pg_stat_archiver"; echec "des identifiants faux n'ont pas fait échouer l'archive"; }
motif="$(kubectl -n donnees logs os-pg-1 -c postgres --since=5m 2>/dev/null | grep -o -E 'InvalidAccessKeyId|SignatureDoesNotMatch|AccessDenied|Forbidden' | head -1 || true)"
[ -n "$motif" ] || echec "échec d'archive sans motif d'accès refusé dans le journal"
echo "  archive refusée (pg_stat_archiver : $(psql_os "select failed_count - $avant from pg_stat_archiver") échec(s), dernier $(psql_os "select last_failed_wal from pg_stat_archiver")) ; motif journalisé : $motif"
flux resume kustomization secrets-zone-1 >/dev/null 2>&1 || echec "reprise de secrets-zone-1"
attendre_ks 300s secrets-zone-1
redemarrer_os_pg
archive_ok "$w" 600 || echec "identifiants rendus par Flux : $w toujours pas archivé"
echo "  identifiants rétablis par Flux, instance redémarrée : $w archivé"

etape "instantané d'OpenBao vers le bucket « sauvegardes de la confiance » (jamais avec les parts)"
c="$(s3 sauvegardes-confiance PUT "sauvegardes-confiance/openbao/instantane-cle-transit.snap" --data-binary @"$T/instantane-openbao.snap")"
[ "$c" = 200 ] || echec "dépôt de l'instantané (HTTP $c)"
c="$(s3 sauvegardes-confiance GET "sauvegardes-confiance?list-type=2")"
grep -q 'openbao/instantane-cle-transit.snap' "$T/s3.out" || echec "instantané absent du bucket"
if grep -q -i 'parts' "$T/s3.out"; then echec "des parts de déverrouillage dans le bucket des sauvegardes"; fi
echo "  instantané déposé ; aucune part de déverrouillage dans le bucket (elles restent locales, chiffrées)"
echo "  bucket preuves : créé, clé propre ; la copie du dernier hachage de la chaîne d'audit y sera écrite côté noyau (plus tard)"
garage_fermer

# ------------------------------------------------------------------------------------------------
# Story 4.5 : l'OS d'associé, image construite depuis les fichiers suivis, déployée par Flux, rejoué
# par son port déclaré au poste. Le binaire de `main` branche des ports absents (attente-4.5, E-1) :
# tout jeton est refusé et `/pret` répond 503. Le gate le dit tel quel et ne compte comme prouvé que
# ce qui l'est (flux 4 en partie) ; les flux 1, 2, 3 et 5 attendent les adaptateurs du noyau.
# ------------------------------------------------------------------------------------------------
os_attendre

etape "OS : santé par son port déclaré, disponibilité dite telle quelle"
c="$(code_os GET /sante)"; [ "$c" = 200 ] || echec "/sante de l'OS : HTTP $c"
c="$(code_os GET /pret)"
[ "$c" = 503 ] || echec "/pret de l'OS : HTTP $c ; attendu 503 tant que les ports sont absents (attente-4.5, E-1) : si les adaptateurs sont branchés, rejouer les flux 1, 2, 3 et 5 ici"
echo "  /sante 200 ; /pret 503 : ports absents (signataire, jetons, habilitations), le pod n'est jamais prêt (E-1)"

etape "@negative (flux 4) : jetons refusés, sans écho de la charge"
graine="graine-4-5-$(od -An -N8 -tx1 /dev/urandom | tr -d ' \n')"
corps="{\"type\":\"proposer\",\"texte\":\"$graine\"}"
commande() {  # <en-tête d'autorisation ou vide> → code ; corps de la réponse dans $T/os.out
  if [ -n "$1" ]; then code_os POST /v1/commandes -H 'Content-Type: application/json' -H "Authorization: Bearer $1" --data-binary "$corps"
  else code_os POST /v1/commandes -H 'Content-Type: application/json' --data-binary "$corps"; fi
}
pas_d_echo() { if grep -q "$graine" "$T/os.out" 2>/dev/null; then echec "la réponse de l'OS reprend la charge ($1)"; fi; }
c="$(commande "")"; pas_d_echo "sans jeton"; [ "$c" = 401 ] || echec "commande sans jeton : HTTP $c, attendu 401"
c2="$(commande "eyJhbGciOiJub25lIn0.eyJzdWIiOiJmYXV4In0.")"; pas_d_echo "jeton forgé"; [ "$c2" = 401 ] || echec "jeton forgé (alg none) : HTTP $c2, attendu 401"  # gitleaks:allow (jeton forgé exprès, alg none, sujet « faux » : doit être refusé)
j_agent="$(jeton_brut os-agent -d grant_type=client_credentials --data-urlencode "client_secret@"<(lire_royaume secret-agent))"
[ "$j_agent" != ECHEC ] || echec "jeton d'agent non obtenu de Keycloak"
c3="$(commande "$j_agent")"; pas_d_echo "jeton d'agent"
case "$c3" in 401|403) ;; *) echec "jeton d'agent valide : HTTP $c3, attendu un refus (401 ou 403)" ;; esac
j_pers="$(jeton_brut os-personne -d grant_type=password -d username=personne-fictive-1 --data-urlencode "password@"<(lire_royaume mot-de-passe-personne-1))"  # gitleaks:allow (compte fictif du royaume de test)
[ "$j_pers" != ECHEC ] || echec "jeton de personne non obtenu de Keycloak"
c4="$(commande "$j_pers")"; pas_d_echo "jeton de personne"
echo "  sans jeton $c ; jeton forgé $c2 ; jeton d'agent de Keycloak $c3 ; aucune réponse ne reprend la charge semée" | tee "$R/flux-4.txt"
echo "  jeton de personne VALIDE de Keycloak : HTTP $c4 — refusé lui aussi : le vérificateur est absent (E-1),"
echo "  donc le refus du flux 4 n'est pas encore celui d'un jeton jugé ; flux 1, 2, 3, 5 : non prouvés ici" | tee -a "$R/flux-4.txt"

etape "OS : latence (95ᵉ centile) et mémoire — mesure, pas gate (story 4.5, v0.2 I-5)"
mesurer() {  # <libellé> <n> <commande curl…> : 95ᵉ centile et médiane en ms
  local lib="$1" n="$2"; shift 2
  for _ in $(seq "$n"); do "$@"; done | python3 -c 'import sys
t=sorted(float(x)*1000 for x in sys.stdin.read().split())
q=lambda p: t[min(len(t)-1, int(round(p*(len(t)-1))))]
print(f"  {sys.argv[1]} : n={len(t)} médiane {q(.5):.1f} ms, p95 {q(.95):.1f} ms, max {t[-1]:.1f} ms")' "$lib"
}
base="http://127.0.0.1:$(port_hote 30081)"
{ echo "# $(date -Iseconds) — OS par son NodePort (poste → kube-proxy → pod), curl séquentiel"
  mesurer "GET /sante" 300 curl -s -o /dev/null -w '%{time_total}\n' --max-time 5 "$base/sante"
  mesurer "POST /v1/commandes sans jeton (refus 401)" 300 curl -s -o /dev/null -w '%{time_total}\n' --max-time 5 -X POST -H 'Content-Type: application/json' --data-binary "$corps" "$base/v1/commandes"
  mesurer "POST /v1/commandes, jeton d'agent (refus)" 300 curl -s -o /dev/null -w '%{time_total}\n' --max-time 5 -X POST -H 'Content-Type: application/json' -H "Authorization: Bearer $j_agent" --data-binary "$corps" "$base/v1/commandes"
} | tee "$R/latence-os.txt"

etape "aucune politique réseau hors déclaration dans les zones (une brique n'ouvre rien d'elle-même)"
hors="$(kubectl get netpol -A -o json | python3 -c 'import json,sys,yaml
d=yaml.safe_load(open(sys.argv[1])); zones=set(d["espaces"])
for n in json.load(sys.stdin)["items"]:
    m=n["metadata"]
    an=m.get("annotations") or {}; sp=n["spec"]
    # Isolation du socle (story 4.5) : marquée par son gabarit, sans aucune règle, donc sans ouverture.
    isole = an.get("kongruenz.coop/gabarit") == "socle.networkpolicy" and not sp.get("ingress") and not sp.get("egress")
    if m["namespace"] in zones and m["name"] not in ("refus-par-defaut","dns-sortant") and "kongruenz.coop/flux" not in an and not isole:
        print(m["namespace"]+"/"+m["name"])' "$FLUX")"
[ -z "$hors" ] || echec "politique réseau posée hors de flux.yaml : $hors"
echo "  $(kubectl get netpol -A --no-headers | wc -l) politiques, toutes déclarées (ou isolation du socle, qui n'ouvre rien)"

etape "exposition au poste : seuls les Services déclarés, et la politique déclarée les ouvre"
exposes="$(kubectl get svc -A -o json | python3 -c 'import json,sys
for s in json.load(sys.stdin)["items"]:
    if s["spec"].get("type") in ("NodePort", "LoadBalancer"):
        print(s["metadata"]["namespace"] + "/" + s["metadata"]["name"], (s["metadata"].get("annotations") or {}).get("kongruenz.coop/flux", "-"))')"
echo "$exposes" | sed 's/^/  /'
[ "$exposes" = "confiance/keycloak-poste associe-vers-keycloak
os/os-poste associe-vers-os" ] || echec "un Service exposé au poste n'est pas déclaré, ou un déclaré manque"
code_poste() { curl -s -o /dev/null -w '%{http_code}' --max-time 8 "http://127.0.0.1:$1${2:-/}" 2>/dev/null; }
[ "$(code_poste 30080 /realms/kongruenz-essai)" = 200 ] || echec "Keycloak injoignable depuis le poste par son Service déclaré"
[ "$(code_poste 30081 /sante)" = 200 ] || echec "OS injoignable depuis le poste par son Service déclaré"
[ "$(code_poste 30082)" = 000 ] || echec "le port 30082 du poste répond sans Service déclaré"
echo "  30080 → Keycloak (déclaré, HTTP 200) ; 30081 → OS (déclaré, /sante 200) ; 30082 : aucune réponse"
# Contre-épreuve : sans son ouverture déclarée (ipBlock de l'origine poste), Keycloak ne répond plus
# au poste ; la politique, pas le Service seul, porte l'ouverture.
flux suspend kustomization plomberie-zone-2 >/dev/null 2>&1 || echec "suspension de plomberie-zone-2"
kubectl -n confiance get netpol associe-vers-keycloak-entree -o yaml >"$T/np-poste.yaml"
kubectl -n confiance delete netpol associe-vers-keycloak-entree >/dev/null
sleep 8; sans="$(code_poste 30080 /realms/kongruenz-essai)"
flux resume kustomization plomberie-zone-2 >/dev/null 2>&1 || echec "reprise de plomberie-zone-2"
attendre_ks 300s plomberie-zone-2
timeout 60 bash -c 'until [ "$(curl -s -o /dev/null -w "%{http_code}" --max-time 5 http://127.0.0.1:30080/realms/kongruenz-essai)" = 200 ]; do sleep 3; done' \
  || echec "ouverture rétablie par Flux, Keycloak toujours injoignable"
[ "$sans" = 000 ] || echec "sans son ouverture déclarée, Keycloak répond encore au poste (HTTP $sans)"
echo "  contre-épreuve : ouverture retirée → aucune réponse ; rétablie par Flux → 200"
# Même contre-épreuve pour l'OS : deux flux déclarés l'ouvrent au poste (associé et cockpit).
flux suspend kustomization plomberie-zone-1 >/dev/null 2>&1 || echec "suspension de plomberie-zone-1"
kubectl -n os delete netpol associe-vers-os-entree cockpit-vers-os-entree >/dev/null || echec "retrait des ouvertures de l'OS"
sleep 8; sans="$(code_poste 30081 /sante)"
flux resume kustomization plomberie-zone-1 >/dev/null 2>&1 || echec "reprise de plomberie-zone-1"
attendre_ks 300s plomberie-zone-1
timeout 60 bash -c 'until [ "$(curl -s -o /dev/null -w "%{http_code}" --max-time 5 http://127.0.0.1:30081/sante)" = 200 ]; do sleep 3; done' \
  || echec "ouvertures de l'OS rétablies par Flux, OS toujours injoignable"
[ "$sans" = 000 ] || echec "sans ses ouvertures déclarées, l'OS répond encore au poste (HTTP $sans)"
echo "  contre-épreuve OS : ouvertures retirées → aucune réponse ; rétablies par Flux → 200"

etape "manifeste invalide : sa Kustomization seule échoue (@negative)"
kubectl apply -f - >/dev/null <<'KS' || echec "Kustomization d'essai"
apiVersion: kustomize.toolkit.fluxcd.io/v1
kind: Kustomization
metadata:
  name: essai-invalide
  namespace: flux-system
spec:
  interval: 10m
  path: ./tests/flux-invalide
  prune: true
  sourceRef:
    kind: OCIRepository
    name: deploiement
KS
timeout 180 bash -c 'until kubectl -n flux-system get kustomization essai-invalide -o jsonpath="{.status.conditions[?(@.type==\"Ready\")].status}" 2>/dev/null | grep -q False; do sleep 3; done' \
  || echec "le manifeste invalide n'a pas fait échouer sa Kustomization"
etats="$(kubectl -n flux-system get kustomization -o jsonpath='{range .items[*]}{.metadata.name}={.status.conditions[?(@.type=="Ready")].status} {end}')"
echo "  $etats"
for k in plomberie-zone-1 plomberie-zone-2 techniques secrets-zone-2 briques-zone-2 os-zone-1; do
  grep -q "$k=True" <<<"$etats" || echec "la Kustomization $k est tombée avec le manifeste invalide"
done
kubectl -n flux-system delete kustomization essai-invalide >/dev/null

etape "mémoire (briques de confiance et de données levées)"
{ echo "# $(date -Iseconds) — poste-k3d × dev, Flux + OpenBao + Keycloak (opérateur, base, royaume) + Garage + base de l'OS + OS d'associé"; free -m
  docker stats --no-stream --format '{{.Name}}\t{{.MemUsage}}\t{{.CPUPerc}}' $(docker ps --format '{{.Names}}' | grep -E "^k3d-($GRAPPE|$REGISTRE)")
  echo "# par conteneur (crictl, working set)"
  docker exec "k3d-$GRAPPE-server-0" crictl stats -o json 2>/dev/null | python3 -c 'import json,sys
d=json.load(sys.stdin)["stats"]
m=lambda s: int(((s.get("memory") or {}).get("workingSetBytes") or {}).get("value", 0))/1048576
for s in sorted(d, key=m, reverse=True):
    l=s["attributes"]["labels"]
    n="/".join(l.get("io.kubernetes."+k, "?") for k in ("pod.namespace", "pod.name", "container.name"))
    if m(s) > 0: print(f"{m(s):7.0f} Mio  {n}")
print(f"{sum(map(m, d)):7.0f} Mio  total")'; } | tee "$R/memoire-briques.txt"

echo ""
echo "terrain: 🟢 refus par défaut prouvé entre espaces de noms et depuis le poste sur poste-k3d × dev ; OpenBao (transit, redémarrage, déverrouillage) et Keycloak (royaume, jetons de 300 s), Garage (quatre buckets cloisonnés) et base de l'OS (archive continue, sauvegarde de base) levés par Flux ; OS d'associé déployé par Flux à son empreinte (santé, refus de jetons ; flux 1, 2, 3, 5 non prouvés : ports absents) ; exposition au poste par Services et politiques déclarés (rapports : $R)."
