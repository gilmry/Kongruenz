#!/usr/bin/env bash
# Livraison locale (story 4.5, phase L) : lève poste-k3d × dev avec toutes ses briques et l'OS
# d'associé, depuis Git, par le chemin du gate `terrain` (harness/terrain-lever.sh), puis LAISSE LA
# GRAPPE LEVÉE. Données fictives seulement : clés age de TEST, secrets tirés au hasard.
#
# Usage : bash harness/livrer-local.sh [--arreter | --detruire | --etat]
#   (sans option)  livre ou met à jour : lève la grappe si elle n'existe pas, sinon la redémarre si
#                  elle est arrêtée, déverrouille OpenBao s'il est scellé, pousse l'artefact du
#                  commit courant (mêmes secrets chiffrés qu'à la première levée), attend l'OS, fait
#                  le smoke. Rejouable : rien n'est réinitialisé ni retiré.
#   --arreter      arrête la grappe et son registre (données gardées) ; relancer : sans option.
#   --detruire     supprime la grappe, son registre, son réseau et l'état local de la livraison.
#   --etat         dit si la grappe tourne, et l'adresse.
#
# Instance distincte de celle du gate : grappe `kongruenz-livre`, registre `kongruenz-registre-livre`
# (127.0.0.1:5112), ports de l'hôte 31080 (Keycloak), 31081 (OS), 31082 ; état local dans
# deploiement/poste-k3d/local/livre/ (ignoré par git), sous-réseau compris. Le gate ne la détruit pas
# et se lève sur un autre sous-réseau libre (E-3) ; seule la mémoire du poste les sépare.
# Mémoire : il faut 2,5 Go disponibles ; sinon on attend au plus 20 minutes (gates des autres).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
D="$KZ_RACINE/deploiement"; P="$D/plomberie"; FLUX="$P/flux.yaml"
source "$D/versions.env"
export KZ_GRAPPE=kongruenz-livre KZ_REGISTRE=kongruenz-registre-livre KZ_REGISTRE_PORT=5112 KZ_PORTS_HOTE="31080 31081 31082"
source "$KZ_RACINE/harness/terrain-lever.sh"
source "$KZ_RACINE/harness/smoke-os.sh"
source "$KZ_RACINE/harness/flux-os.sh"
source "$KZ_RACINE/harness/journaux-propres.sh"
L="$KZ_RACINE/deploiement/poste-k3d/local/livre"; mkdir -p "$L"; chmod 700 "$L"
export KUBECONFIG="$L/kubeconfig"
ADRESSE="http://127.0.0.1:$(port_hote 30081)"
echec() { echo "livraison: 🔴 $*"; exit 1; }

arret_dit() {
  echo "  arrêter (données gardées) : bash harness/livrer-local.sh --arreter"
  echo "  détruire                  : bash harness/livrer-local.sh --detruire"
}

case "${1:-}" in
  --arreter)
    grappe_existe "$KZ_GRAPPE" || { echo "livraison: aucune grappe $KZ_GRAPPE"; exit 0; }
    timeout 300 k3d cluster stop "$KZ_GRAPPE" >/dev/null || echec "arrêt de la grappe"
    docker stop "k3d-$KZ_REGISTRE" >/dev/null 2>&1
    echo "livraison: grappe $KZ_GRAPPE arrêtée, données gardées ; relancer : bash harness/livrer-local.sh"
    exit 0 ;;
  --detruire)
    k3d cluster delete "$KZ_GRAPPE" >/dev/null 2>&1
    k3d registry delete "k3d-$KZ_REGISTRE" >/dev/null 2>&1
    docker network rm "k3d-$KZ_GRAPPE" >/dev/null 2>&1
    rm -rf "$L"
    echo "livraison: grappe $KZ_GRAPPE, registre et état local supprimés"
    exit 0 ;;
  --etat)
    if grappe_existe "$KZ_GRAPPE" && smoke_os "$ADRESSE"; then echo "livraison: 🟢 $KZ_GRAPPE tourne, OS sur $ADRESSE"; arret_dit; exit 0; fi
    echo "livraison: grappe $KZ_GRAPPE absente ou OS muet"; exit 1 ;;
  "") ;;
  *) echo "usage : bash harness/livrer-local.sh [--arreter | --detruire | --etat]"; exit 2 ;;
esac

# La levée est lourde : elle prend une place du verrou commun, comme le gate (ne pas l'envelopper
# dans `lourd`). La grappe, elle, reste levée après la sortie.
if [ -z "${KZ_LIVRAISON_VERROUILLEE:-}" ]; then
  for o in k3d kubectl kustomize docker python3 flux helm sops age age-keygen curl nc git; do
    command -v "$o" >/dev/null || echec "$o absent"
  done
  # Mémoire : 2,5 Go disponibles, sinon attente bornée (20 min) que les gates des autres passent.
  debut=$(date +%s)
  until [ "$(free -m | awk '/^Mem:/ {print $7}')" -ge 2500 ]; do
    [ $(( $(date +%s) - debut )) -lt 1200 ] || echec "moins de 2,5 Go disponibles après 20 minutes d'attente (free -m) : livraison reportée"
    echo "  [attente-memoire] $(free -m | awk '/^Mem:/ {print $7}') Mo disponibles, attente des gates en cours…"
    sleep 30
  done
  export KZ_LIVRAISON_VERROUILLEE=1
  verrouille nice -n 19 bash "${BASH_SOURCE[0]}" "$@"; exit $?
fi

T="$(mktemp -d)"
trap 'garage_fermer; rm -rf "$T/clair" "$T"' EXIT
# Sous-réseau : celui de la première livraison, gardé dans l'état local (E-3).
if grappe_existe "$KZ_GRAPPE" && [ -s "$L/sous-reseau" ]; then KZ_SOUS_RESEAU="$(cat "$L/sous-reseau")"; fi
instance_deploiement

if grappe_existe "$KZ_GRAPPE"; then
  etape "grappe $KZ_GRAPPE déjà livrée : redémarrage si besoin, mise à jour depuis le commit courant"
  docker start "k3d-$KZ_REGISTRE" >/dev/null 2>&1 || echec "registre k3d-$KZ_REGISTRE"
  timeout 300 k3d cluster start "$KZ_GRAPPE" --wait --timeout 240s >"$T/k3d.log" 2>&1 || { tail -5 "$T/k3d.log"; echec "démarrage de la grappe"; }
  k3d kubeconfig get "$KZ_GRAPPE" >"$KUBECONFIG"
  attendre_noeud
  [ -d "$L/secrets-chiffres" ] || echec "grappe sans ses secrets chiffrés ($L/secrets-chiffres) : --detruire puis relivrer"
else
  etape "première livraison : ports et noms libres"
  ports_libres
  rm -rf "$L/secrets-chiffres" "$L/parts-openbao.age"
  lever_grappe
  echo "$KZ_SOUS_RESEAU" >"$L/sous-reseau"
  installer_flux
fi

etape "secrets d'amorçage (clés age de TEST, valeurs fictives tirées une fois, gardées chiffrées)"
cles_age
if [ ! -d "$L/secrets-chiffres" ]; then
  secrets_chiffres "$T/secrets" && mv "$T/secrets" "$L/secrets-chiffres"
else
  echo "  secrets chiffrés de la première livraison repris ($L/secrets-chiffres)"
  # Un secret ajouté depuis la première livraison (story 4.5b : rôle applicatif, jeton OpenBao de
  # l'OS) est tiré et chiffré ; ceux qui existent ne sont jamais retirés (aucune valeur ne change).
  secrets_chiffres "$T/neufs" >/dev/null
  for f in "$T"/neufs/zone-*/*.sops.yaml; do
    z="$(basename "$(dirname "$f")")"
    [ -e "$L/secrets-chiffres/$z/$(basename "$f")" ] && continue
    cp "$f" "$L/secrets-chiffres/$z/" && echo "  secret ajouté : $z/$(basename "$f" .sops.yaml)"
  done
  rm -rf "$T/neufs"
fi

etape "charts, image de l'OS et artefact du commit courant au registre local"
pousser_charts
pousser_image_os
pousser_artefact "$L/secrets-chiffres"
amorcer_flux
dns_poste
timeout 120 flux reconcile source oci deploiement -n flux-system >/dev/null 2>&1 || true
attendre_ks 600s plomberie-zone-1 plomberie-zone-2 techniques secrets-zone-1 secrets-zone-2

etape "OpenBao : initialisé une fois, déverrouillé à chaque levée"
openbao_pret
echo "  OpenBao descellé ; transit et clé signature-audit présents"
openbao_jeton_os

etape "Keycloak, Garage, base de l'OS"
attendre_keycloak
attendre_ks 1200s briques-zone-1
kubectl -n donnees rollout status statefulset/garage --timeout=300s >/dev/null || echec "Garage non prêt"
kubectl -n donnees wait cluster/os-pg --for=condition=Ready --timeout=900s >/dev/null || echec "os-pg non prête"
garage_ouvrir
garage_buckets
garage_fermer
os_base_migrer

# La pile repoussée garde sa version (0.1.0) : source-controller compare la version, pas le contenu,
# et garde la pile qu'il a déjà (attente-4.5 E-12). Une grappe déjà livrée tournerait donc l'ancienne
# configuration ; on retire le HelmChart en cache pour que helm-controller le recrée et tire la pile.
attendre_ks 900s os-zone-1
kubectl -n flux-system delete helmcharts.source.toolkit.fluxcd.io os-os --ignore-not-found --wait=true >/dev/null \
  || echec "retrait de la pile de l'OS en cache"
timeout 300 flux reconcile helmrelease os -n os >/dev/null 2>&1 || echec "HelmRelease de l'OS après la pile repoussée"
kubectl -n flux-system wait helmcharts.source.toolkit.fluxcd.io/os-os --for=condition=Ready --timeout=300s >/dev/null \
  || echec "pile de l'OS non retirée du registre local"
# helm-controller ne compare que la version de la pile et les valeurs : même version, mêmes valeurs,
# il ne relance pas la mise à jour. Elle est forcée une fois, sur la pile qu'on vient de tirer.
timeout 300 flux reconcile helmrelease os -n os --force >/dev/null 2>&1 || echec "mise à jour forcée de la HelmRelease de l'OS"

os_attendre

etape "smoke"
smoke_os "$ADRESSE" || echec "smoke de l'OS livré"
pret_os "$ADRESSE" || echec "/pret de l'OS jamais 200 : base, OpenBao ou Keycloak injoignable depuis l'OS (attente-4.5 E-1)"
echo "  /pret : HTTP 200 (base, OpenBao, Keycloak, vue reconstruite)"

etape "flux critiques contre l'OS livré (story 4.5b)"
flux_os "$ADRESSE" "http://127.0.0.1:$(port_hote 30080)" || echec "flux critiques de l'OS livré"

etape "ni secret ni donnée personnelle dans les journaux et les métriques (story 4.7, DoD 8)"
journaux_propres || echec "secret ou donnée personnelle dans les journaux ou les métriques"

echo ""
echo "livraison: 🟢 poste-k3d × dev livré et LAISSÉ LEVÉ — grappe $KZ_GRAPPE"
echo "  OS d'associé : $ADRESSE   (/sante, /pret, POST /v1/commandes)"
echo "  Keycloak     : http://127.0.0.1:$(port_hote 30080)/realms/kongruenz-tranche"
echo "  kubectl      : KUBECONFIG=deploiement/poste-k3d/local/livre/kubeconfig kubectl get pods -A"
arret_dit
