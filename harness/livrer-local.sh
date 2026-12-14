#!/usr/bin/env bash
# Livraison locale (story 4.5, phase L) : lève poste-k3d × dev avec toutes ses briques et l'OS
# d'associé, depuis Git, par le chemin du gate `terrain` (harness/terrain-lever.sh), puis LAISSE LA
# GRAPPE LEVÉE. Données fictives seulement : clés age de TEST, secrets tirés au hasard.
#
# Usage : bash harness/livrer-local.sh [--arreter | --detruire | --etat | --preuve
#                                       | --reconstruire [--instant <horodatage>] | --relire <id> <intacte|absente>]
#   (sans option)  livre ou met à jour : lève la grappe si elle n'existe pas, sinon la redémarre si
#                  elle est arrêtée, déverrouille OpenBao s'il est scellé, pousse l'artefact du
#                  commit courant (mêmes secrets chiffrés qu'à la première levée), attend l'OS, fait
#                  le smoke. Rejouable : rien n'est réinitialisé ni retiré.
#   --arreter      arrête la grappe et son registre (données gardées) ; relancer : sans option.
#   --detruire     supprime la grappe, son registre, son réseau et l'état local de la livraison ; le
#                  Garage de sauvegarde et le kit de reprise, hors de la grappe, sont GARDÉS (ADR-020).
#   --etat         dit si la grappe tourne, et l'adresse.
#   --preuve       (story 4.6) écrit une proposition par l'OS, force l'archive du segment courant,
#                  et consigne dans le kit son identifiant, le nombre d'entrées, la génération et
#                  l'instant (UTC) qui suit l'écriture.
#   --reconstruire depuis un poste sans grappe (DoD 7, ADR-020) : grappe neuve depuis Git, OpenBao
#                  restauré depuis le Garage de sauvegarde AVANT la base, base restaurée par CNPG
#                  depuis l'archive de la génération courante (au dernier segment, ou à --instant),
#                  dans une génération neuve ; puis la dernière preuve est relue par l'OS. Refuse
#                  si la grappe existe, si le kit n'a pas de génération ou si l'archive n'a pas de
#                  sauvegarde de base (jamais de base vide en silence). Le mode est choisi ici,
#                  jamais déduit de l'archive.
#   --relire <id> <intacte|absente> : la chaîne d'une proposition, lue par l'OS.
#
# Instance : KZ_INSTANCE=livre (défaut) ou reprise (instance du gate `reconstruction`, harness/
# run-reconstruction.sh : grappe `kongruenz-reprise`, registre 127.0.0.1:5113, ports 32080-32082,
# état local deploiement/poste-k3d/local/reprise/). Garage de sauvegarde : conteneur
# `kz-sauvegardes-<instance>`, état ~/.local/state/kongruenz-sauvegardes/<instance>/ (ou
# KZ_SAUVEGARDES_ETAT), S3 sur 127.0.0.1:13931 (livre) ou 13941 (reprise), administration sur le port suivant.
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
echec() { echo "livraison: 🔴 $*"; exit 1; }
KZ_INSTANCE="${KZ_INSTANCE:-livre}"
case "$KZ_INSTANCE" in
  livre) export KZ_GRAPPE=kongruenz-livre KZ_REGISTRE=kongruenz-registre-livre KZ_REGISTRE_PORT=5112 KZ_PORTS_HOTE="31080 31081 31082" KZ_SAUVEGARDES_PORT=13931 ;;  # administration : port suivant
  reprise) export KZ_GRAPPE=kongruenz-reprise KZ_REGISTRE=kongruenz-registre-reprise KZ_REGISTRE_PORT=5113 KZ_PORTS_HOTE="32080 32081 32082" KZ_SAUVEGARDES_PORT=13941 ;;
  *) echec "instance inconnue : $KZ_INSTANCE (livre ou reprise)" ;;
esac
export KZ_INSTANCE KZ_SAUVEGARDES_NOM="kz-sauvegardes-$KZ_INSTANCE"
export KZ_SAUVEGARDES_ETAT="${KZ_SAUVEGARDES_ETAT:-$HOME/.local/state/kongruenz-sauvegardes/$KZ_INSTANCE}"
source "$KZ_RACINE/harness/terrain-lever.sh"
source "$KZ_RACINE/harness/smoke-os.sh"
source "$KZ_RACINE/harness/flux-os.sh"
source "$KZ_RACINE/harness/journaux-propres.sh"
source "$KZ_RACINE/harness/sauvegardes.sh"
L="$KZ_RACINE/deploiement/poste-k3d/local/$KZ_INSTANCE"
export KUBECONFIG="$L/kubeconfig"
ADRESSE="http://127.0.0.1:$(port_hote 30081)"
KC="http://127.0.0.1:$(port_hote 30080)"
RECONSTRUIRE=""; INSTANT=""

# sql_os <requête> : sur le primaire de os-pg, en superutilisateur local (lecture du harnais).
sql_os() {
  local p
  p="$(kubectl -n donnees get pod -l cnpg.io/cluster=os-pg,cnpg.io/instanceRole=primary -o jsonpath='{.items[0].metadata.name}')"
  [ -n "$p" ] || return 1
  kubectl -n donnees exec -i "$p" -c postgres -- psql -U postgres -d kongruenz -v ON_ERROR_STOP=1 -qtA -c "$1"
}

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
    sauvegardes_debrancher
    k3d cluster delete "$KZ_GRAPPE" >/dev/null 2>&1
    k3d registry delete "k3d-$KZ_REGISTRE" >/dev/null 2>&1
    docker network rm "k3d-$KZ_GRAPPE" >/dev/null 2>&1
    rm -rf "$L"
    echo "livraison: grappe $KZ_GRAPPE, registre et état local supprimés ; gardés : Garage de sauvegarde $KZ_SAUVEGARDES_NOM et kit ($KZ_SAUVEGARDES_ETAT)"
    exit 0 ;;
  --preuve)
    grappe_existe "$KZ_GRAPPE" && pret_os "$ADRESSE" 30 >/dev/null || echec "grappe $KZ_GRAPPE absente ou OS non prêt"
    T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
    sauvegardes_lever >/dev/null
    etape "preuve consignée avant une opération (story 4.6)"
    id="$(flux_py "$ADRESSE" "$KC" ecrire | awk '/^PROPOSITION / {print $2}')"
    [[ "$id" =~ ^[0-9a-f-]{36}$ ]] || echec "proposition de preuve non écrite"
    n="$(sql_os "SELECT count(*) FROM audit_entrees")" || echec "compte des entrées"
    w="$(sql_os "SELECT pg_walfile_name(pg_current_wal_lsn())")" && sql_os "SELECT pg_switch_wal()" >/dev/null || echec "bascule du segment"
    debut=$(date +%s)
    until [ "$(sql_os "SELECT coalesce(last_archived_wal, '') >= '$w' FROM pg_stat_archiver")" = t ]; do
      [ $(( $(date +%s) - debut )) -lt 300 ] || echec "segment $w non archivé au Garage de sauvegarde"
      sleep 5
    done
    instant="$(sql_os "SELECT to_char(clock_timestamp() AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS.US') || '+00'")"
    printf '%s\t%s\t%s\t%s\n' "$id" "$n" "$(sv_generation)" "$instant" >"$(sv_kit)/preuve"
    echo "  proposition $id ; $n entrées ; génération $(sv_generation) ; segment $w archivé ; instant $instant"
    echo "livraison: 🟢 preuve consignée dans le kit"
    exit 0 ;;
  --relire)
    [ $# = 3 ] && [[ "$2" =~ ^[0-9a-f-]{36}$ ]] && [[ "$3" =~ ^(intacte|absente)$ ]] || echec "usage : --relire <id> <intacte|absente>"
    grappe_existe "$KZ_GRAPPE" || echec "grappe $KZ_GRAPPE absente"
    T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
    if [ "$3" = intacte ]; then flux_py "$ADRESSE" "$KC" relire "$2" || exit 1; else flux_py "$ADRESSE" "$KC" absente "$2" || exit 1; fi
    exit 0 ;;
  --reconstruire)
    RECONSTRUIRE=1
    if [ "${2:-}" = --instant ]; then
      INSTANT="${3:-}"
      [[ "$INSTANT" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}\ [0-9:.]+\+00$ ]] || echec "instant hors forme (AAAA-MM-JJ HH:MM:SS[.µs]+00)"
    elif [ -n "${2:-}" ]; then echec "usage : --reconstruire [--instant <horodatage>]"; fi ;;
  --etat)
    if grappe_existe "$KZ_GRAPPE" && smoke_os "$ADRESSE"; then echo "livraison: 🟢 $KZ_GRAPPE tourne, OS sur $ADRESSE"; arret_dit; exit 0; fi
    echo "livraison: grappe $KZ_GRAPPE absente ou OS muet"; exit 1 ;;
  "") ;;
  *) echo "usage : bash harness/livrer-local.sh [--arreter | --detruire | --etat | --preuve | --reconstruire [--instant <horodatage>] | --relire <id> <intacte|absente>]"; exit 2 ;;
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

mkdir -p "$L"; chmod 700 "$L"
T="$(mktemp -d)"
trap 'garage_fermer; rm -rf "$T/clair" "$T"' EXIT
sauvegardes_lever
# Sous-réseau : celui de la première livraison, gardé dans l'état local (E-3).
if grappe_existe "$KZ_GRAPPE" && [ -s "$L/sous-reseau" ]; then KZ_SOUS_RESEAU="$(cat "$L/sous-reseau")"; fi
instance_deploiement

if [ -n "$RECONSTRUIRE" ]; then
  etape "reconstruction (DoD 7, ADR-020) : grappe neuve depuis Git, sauvegardes du Garage hors de la grappe"
  grappe_existe "$KZ_GRAPPE" && echec "la grappe $KZ_GRAPPE existe : une reconstruction part d'un poste sans grappe (--detruire d'abord)"
  # La source est la dernière génération RESTAURABLE (sauvegarde de base et OpenBao gardés au bout
  # d'une livraison verte), pas la dernière allouée : une reconstruction ratée ne la déplace pas.
  source_gen="$(sv_restaurable)"
  [ "$source_gen" -ge 1 ] || echec "kit sans génération restaurable : rien à restaurer"
  sauvegardes_source_presente "$source_gen" || echec "archive os-pg-g$source_gen sans sauvegarde de base : reconstruction refusée (jamais de base vide)"
  [ -f "$(sv_kit)/parts-openbao-g$source_gen.age" ] || echec "kit sans parts d'OpenBao de la génération $source_gen : reconstruction refusée"
  echo "  source : os-pg-g$source_gen, sauvegarde de base présente ; instant : ${INSTANT:-le dernier segment archivé}"
fi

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
  # Base neuve ou restaurée : génération suivante (ADR-020 § 5 et 6), choisie ici.
  if [ -n "$RECONSTRUIRE" ]; then sauvegardes_generation_neuve "$source_gen" "$INSTANT"; else sauvegardes_generation_neuve; fi
fi
# Grappe déjà livrée avant le Garage de sauvegarde (bascule de la story 4.6) : sa base, qui garde ses
# données, archive désormais dans une génération neuve ; une sauvegarde de base suit, plus bas.
BASCULE=""
if [ "$(sv_generation)" -lt 1 ]; then BASCULE=1; sauvegardes_generation_neuve; fi
sauvegardes_brancher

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
  # Les identifiants des buckets de sauvegarde viennent du kit (ADR-020 § 4) : toujours repris de lui.
  cp "$T/neufs/zone-1/os-pg-archive.sops.yaml" "$L/secrets-chiffres/zone-1/" \
    && cp "$T/neufs/zone-2/garage-sauvegardes-confiance.sops.yaml" "$L/secrets-chiffres/zone-2/" || echec "identifiants de sauvegarde du kit"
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

# Base restaurée (reconstruction, ou son rejeu après un échec) : OpenBao ne s'initialise jamais à
# neuf ; il est restauré depuis la génération source s'il est encore vide.
[ -n "$(sv_origine)" ] && openbao_restaurer "$(sv_origine)"
etape "OpenBao : initialisé une fois, déverrouillé à chaque levée"
openbao_pret
echo "  OpenBao descellé ; transit et clé signature-audit présents"
openbao_jeton_os

etape "Keycloak, Garage, base de l'OS"
attendre_keycloak
attendre_ks 1200s briques-zone-1
kubectl -n donnees rollout status statefulset/garage --timeout=300s >/dev/null || echec "Garage non prêt"
kubectl -n donnees wait cluster/os-pg --for=condition=Ready --timeout=900s >/dev/null || echec "os-pg non prête"
if [ -n "$BASCULE" ]; then
  # L'instance garde l'adresse et les identifiants d'archive lus à son démarrage (constaté le
  # 2026-12-12, story 4.4) : après la bascule vers le Garage de sauvegarde, elle est redémarrée.
  kubectl -n donnees delete pod -l cnpg.io/cluster=os-pg --wait=true --timeout=180s >/dev/null || echec "redémarrage de os-pg après la bascule"
  timeout 600 bash -c 'until kubectl -n donnees wait cluster/os-pg --for=condition=Ready --timeout=10s >/dev/null 2>&1; do sleep 5; done' \
    || echec "os-pg ne revient pas après la bascule"
  echo "  os-pg redémarrée : archive vers le Garage de sauvegarde (os-pg-g$(sv_generation))"
fi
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

if [ -n "$RECONSTRUIRE" ]; then
  etape "chaîne restaurée relue par l'OS (DoD 7)"
  if [ -s "$(sv_kit)/preuve" ]; then
    IFS=$'\t' read -r p_id p_n p_gen p_instant <"$(sv_kit)/preuve"
    [ "$p_gen" = "$source_gen" ] || echec "la dernière preuve vient de la génération $p_gen, la source est $source_gen"
    flux_py "$ADRESSE" "$KC" relire "$p_id" || echec "proposition de la preuve non relue intacte par l'OS restauré"
    n="$(sql_os "SELECT count(*) FROM audit_entrees")" || echec "compte des entrées restaurées"
    echo "  entrées restaurées : $n (consignées : $p_n)"
    if [ -n "$INSTANT" ] && [ "$INSTANT" = "$p_instant" ]; then
      [ "$n" = "$p_n" ] || echec "restauration à l'instant de la preuve : $n entrées, $p_n consignées"
    else
      [ "$n" -ge "$p_n" ] || echec "restauration au dernier segment : $n entrées, moins que les $p_n consignées"
    fi
    echo "  ✓ chaîne de la preuve intacte, nombre d'entrées tenu"
  else
    echo "  aucune preuve consignée dans le kit : seul /pret atteste la base restaurée"
  fi
fi

etape "flux critiques contre l'OS livré (story 4.5b)"
flux_os "$ADRESSE" "http://127.0.0.1:$(port_hote 30080)" || echec "flux critiques de l'OS livré"

etape "ni secret ni donnée personnelle dans les journaux et les métriques (story 4.7, DoD 8)"
journaux_propres || echec "secret ou donnée personnelle dans les journaux ou les métriques"

etape "sauvegardes au Garage hors de la grappe (ADR-020) : base, puis OpenBao et ses parts"
sauvegarde_de_base
openbao_sauvegarder
sauvegardes_restaurable

echo ""
echo "livraison: 🟢 poste-k3d × dev ${RECONSTRUIRE:+reconstruit et }livré, LAISSÉ LEVÉ — grappe $KZ_GRAPPE (base de génération $(sv_generation))"
echo "  OS d'associé : $ADRESSE   (/sante, /pret, POST /v1/commandes)"
echo "  Keycloak     : http://127.0.0.1:$(port_hote 30080)/realms/kongruenz-tranche"
echo "  kubectl      : KUBECONFIG=deploiement/poste-k3d/local/$KZ_INSTANCE/kubeconfig kubectl get pods -A"
echo "  sauvegardes  : $KZ_SAUVEGARDES_NOM (S3 127.0.0.1:$KZ_SAUVEGARDES_PORT), kit $KZ_SAUVEGARDES_ETAT/kit"
arret_dit
