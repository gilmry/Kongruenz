#!/usr/bin/env bash
# Gate `terrain` (story 4.1, DoD 3), lourd : lève le substrat poste-k3d × dev, prouve le refus par
# défaut sur un vrai contrôleur de politiques, puis détruit la grappe.
#   1. grappe k3d (un serveur, registre local, sans traefik) et ses espaces de noms seuls ;
#   2. sondes serveurs aux étiquettes de flux.yaml, écoutant sur tous les ports des flux ;
#   3. TÉMOIN sans politique : tout doit passer, Internet compris (sinon un refus ne prouve rien) ;
#      l'adresse source du poste vue par les pods y est constatée ;
#   4. plomberie complète appliquée, attente bornée que le contrôleur l'applique ;
#   5. AVEC politiques : seuls les flux déclarés passent, le DNS interne passe, Internet échoue, et
#      depuis le poste seuls les NodePort déclarés passent ;
#   6. mémoire mesurée (free -m, docker stats) ; grappe et registre détruits (trap), eux seuls.
# Les sondes portent les étiquettes déclarées, pas les vraies briques : elles prouvent les politiques.
# Ne touche à aucun autre conteneur. KZ_TERRAIN_GARDER=1 garde la grappe pour l'enquête.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
# Le gate se verrouille lui-même (verrou commun, priorité basse) : ne pas l'envelopper dans `lourd`.
if [ -z "${KZ_TERRAIN_VERROUILLE:-}" ]; then
  export KZ_TERRAIN_VERROUILLE=1; mkdir -p "$(dirname "$KZ_VERROU")"
  exec flock -o "$KZ_VERROU" nice -n 19 bash "${BASH_SOURCE[0]}" "$@"
fi
D="$KZ_RACINE/deploiement"; P="$D/plomberie"; FLUX="$P/flux.yaml"; S="$D/poste-k3d/sondes.py"
source "$D/versions.env"
GRAPPE=kongruenz-terrain; REGISTRE=kongruenz-registre
R="$KZ_RACINE/harness/rapports/terrain"; mkdir -p "$R"
T="$(mktemp -d)"; export KUBECONFIG="$T/kubeconfig"
for o in k3d kubectl kustomize docker python3; do command -v "$o" >/dev/null || { echo "terrain: 🔴 $o absent"; exit 1; }; done

menage() {
  if [ -n "${KZ_TERRAIN_GARDER:-}" ]; then echo "grappe gardée : KUBECONFIG=$KUBECONFIG"; return; fi
  k3d cluster delete "$GRAPPE" >/dev/null 2>&1
  k3d registry delete "k3d-$REGISTRE" >/dev/null 2>&1
  rm -rf "$T"
}
trap menage EXIT
echec() { echo "terrain: 🔴 $*"; exit 1; }
etape() { echo ""; echo "▶ $*"; }

etape "ports et noms libres"
for p in 30080 30081 30082 5111; do
  ss -ltnH "sport = :$p" | grep -q . && echec "port $p de l'hôte déjà pris"
done
k3d cluster list -o json | python3 -c 'import json,sys; sys.exit(any(c["name"]==sys.argv[1] for c in json.load(sys.stdin)))' "$GRAPPE" \
  || echec "une grappe $GRAPPE existe déjà (reste d'une session ? k3d cluster delete $GRAPPE)"

etape "grappe k3d $GRAPPE ($K3S_IMAGE)"
k3d registry create "$REGISTRE" --port 127.0.0.1:5111 >"$T/k3d.log" 2>&1 || { cat "$T/k3d.log"; echec "registre"; }
timeout 300 k3d cluster create --config "$D/poste-k3d/k3d.yaml" --image "$K3S_IMAGE" --wait --timeout 240s >>"$T/k3d.log" 2>&1 \
  || { tail -20 "$T/k3d.log"; echec "création de la grappe"; }
k3d kubeconfig get "$GRAPPE" >"$KUBECONFIG"
kubectl wait --for=condition=Ready node --all --timeout=180s >/dev/null || echec "nœud non prêt"
timeout 180 bash -c 'until kubectl -n kube-system get deploy coredns >/dev/null 2>&1; do sleep 3; done' || echec "coredns absent"
kubectl -n kube-system rollout status deploy/coredns --timeout=180s >/dev/null || echec "coredns non prêt"
kubectl version -o json | python3 -c 'import json,sys; print("  serveur", json.load(sys.stdin)["serverVersion"]["gitVersion"])'

etape "espaces de noms de chaque zone (poste-k3d × dev), sans politique"
for z in "$P"/environnements/dev/poste-k3d/zone-*; do kustomize build "$z"; echo "---"; done >"$T/plomberie.yaml"
python3 "$S" espaces "$T/plomberie.yaml" | kubectl apply -f - >/dev/null || echec "espaces"

etape "sondes serveurs ($SONDE_IMAGE)"
python3 "$S" serveurs "$FLUX" "$SONDE_IMAGE" | kubectl apply -f - >/dev/null || echec "sondes serveurs refusées (Pod Security ?)"
kubectl wait --for=condition=Ready pod -A -l kongruenz.coop/sonde=serveur --timeout=240s >/dev/null || { kubectl get pods -A -o wide; echec "sondes non prêtes"; }
kubectl get pods -A -l kongruenz.coop/sonde=serveur -o json >"$T/pods.json"

# poste <phase> : chaque NodePort de `sondes.py poste`, depuis l'hôte (nc -z, délai 2 s).
poste() {
  : >"$T/poste-$1.txt"
  python3 "$S" poste "$FLUX" | while read -r nom port declare; do
    if timeout 5 nc -z -w 2 127.0.0.1 "$port" 2>/dev/null; then r=OK; else r=ECHEC; fi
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

# Constat du substrat (arrêt A-7) : kube-router admet tout trafic venu du nœud local.
n_local="$(docker exec "k3d-$GRAPPE-server-0" sh -c 'iptables-save | grep -c "addrtype --src-type LOCAL -j ACCEPT"')" || n_local=0
echo "  règles kube-router « nœud local admis » : $n_local (le poste passe par le nœud : non filtrable ici)" | tee "$R/constat-noeud-local.txt"

etape "avec politiques : seuls les flux déclarés passent"
poste politiques
sonder politiques
python3 "$S" juger "$FLUX" politiques "$T/politiques.txt" "$T/poste-politiques.txt" "${n_local:-0}" | tee "$R/verdict-politiques.txt"
verdict=${PIPESTATUS[0]}

etape "mémoire"
{ echo "# $(date -Iseconds) — poste-k3d × dev, sondes seules"; free -m
  docker stats --no-stream --format '{{.Name}}\t{{.MemUsage}}\t{{.CPUPerc}}' $(docker ps --format '{{.Names}}' | grep -E "^k3d-($GRAPPE|$REGISTRE)") ; } | tee "$R/memoire.txt"

echo ""
[ "$verdict" -eq 0 ] || echec "un flux ne se comporte pas comme déclaré (rapports : $R)"
echo "terrain: 🟢 refus par défaut prouvé entre pods sur poste-k3d × dev ; origine poste non prouvée (arrêt A-7) (rapports : $R)."
