#!/usr/bin/env bash
# Gate `reconstruction` (story 4.6, FR-033, DoD 7 ; ADR-020) : lourd, facultatif dans ci.sh
# (KONGRUENZ_RECONSTRUCTION=1). Il rejoue la commande de la livraison locale sur l'instance `reprise`
# (harness/livrer-local.sh, KZ_INSTANCE=reprise), avec SON PROPRE Garage de sauvegarde, jetable,
# jamais celui de la livraison :
#   1. livraison neuve (base de génération 1), preuve A consignée (proposition écrite par l'OS,
#      segment archivé) ;
#   2. destruction : grappe, registre, état local ; seuls restent le Garage de sauvegarde et le kit
#      (le « poste vierge muni de Git » de la DoD 7, plus ce que les associés détiennent) ;
#   3. reconstruction au dernier segment : OpenBao restauré avant la base, base restaurée par CNPG
#      dans la génération 2 ; l'OS relit A intacte, même nombre d'entrées ;
#   4. preuve B consignée, puis une proposition C écrite après l'instant de B ; destruction ;
#   5. reconstruction à l'instant de B (depuis la génération 2, base restaurée d'une base restaurée) :
#      B intacte, autant d'entrées qu'à B, C absente.
# Environ trois levées complètes ; mémoire : 2,5 Go disponibles, comme la livraison.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
if [ -z "${KZ_RECONSTRUCTION_VERROUILLEE:-}" ]; then
  export KZ_RECONSTRUCTION_VERROUILLEE=1; mkdir -p "$(dirname "$KZ_VERROU")"
  verrouille nice -n 19 bash "${BASH_SOURCE[0]}" "$@"; exit $?
fi
LIVRER="$KZ_RACINE/harness/livrer-local.sh"
T="$(mktemp -d)"
export KZ_INSTANCE=reprise KZ_LIVRAISON_VERROUILLEE=1 KZ_SAUVEGARDES_ETAT="$T/sauvegardes"
L="$KZ_RACINE/deploiement/poste-k3d/local/reprise"
K="$KZ_SAUVEGARDES_ETAT/kit"
R="$KZ_RACINE/harness/rapports/reconstruction"; mkdir -p "$R"
echec() { echo "reconstruction: 🔴 $*"; exit 1; }
etape() { echo ""; echo "▶ $*"; }
menage() {
  if [ -n "${KZ_RECONSTRUCTION_GARDER:-}" ]; then echo "grappe et sauvegardes gardées : $KZ_SAUVEGARDES_ETAT"; return; fi
  bash "$LIVRER" --detruire >/dev/null 2>&1
  docker rm -f kz-sauvegardes-reprise >/dev/null 2>&1
  rm -rf "$T"
}
trap menage EXIT

for o in k3d kubectl docker python3 age curl; do command -v "$o" >/dev/null || echec "$o absent"; done
k3d cluster list -o json | python3 -c 'import json,sys; sys.exit(1 if any(c["name"]=="kongruenz-reprise" for c in json.load(sys.stdin)) else 0)' \
  || echec "une grappe kongruenz-reprise existe déjà (reste d'une session ? bash harness/livrer-local.sh --detruire avec KZ_INSTANCE=reprise)"
docker inspect kz-sauvegardes-reprise >/dev/null 2>&1 && echec "un conteneur kz-sauvegardes-reprise existe déjà (reste d'une session ? docker rm -f kz-sauvegardes-reprise)"

livrer() {  # <journal> [options de livrer-local.sh]
  local j="$R/$1.txt"; shift
  bash "$LIVRER" "$@" >"$j" 2>&1; local r=$?
  tail -3 "$j" | sed 's/^/  /'
  return "$r"
}
preuve() { IFS=$'\t' read -r P_ID P_N P_GEN P_INSTANT <"$K/preuve"; }
detruire_poste() {
  bash "$LIVRER" --detruire >"$R/destruction-$1.txt" 2>&1 || echec "destruction ($1)"
  [ ! -e "$L" ] || echec "état local de l'instance resté après destruction ($L)"
  docker ps -a --format '{{.Names}}' | grep -q '^k3d-kongruenz-reprise' && echec "conteneur de la grappe resté après destruction"
  [ "$(docker inspect -f '{{.State.Running}}' kz-sauvegardes-reprise 2>/dev/null)" = true ] || echec "Garage de sauvegarde arrêté par la destruction"
  echo "  poste sans grappe ni état local ; restent le Garage de sauvegarde et le kit ($(ls "$K" | tr '\n' ' '))"
}

etape "1. livraison neuve (génération 1), puis preuve A"
livrer livraison-g1 || echec "livraison neuve (journal : $R/livraison-g1.txt)"
[ "$(cat "$K/generation")" = 1 ] && [ "$(cat "$K/restaurable")" = 1 ] || echec "génération 1 non restaurable après la livraison neuve"
livrer preuve-a --preuve || echec "preuve A"
preuve; A="$P_ID"; N_A="$P_N"
echo "  A = $A ; $N_A entrées"

etape "2. destruction du poste"
detruire_poste 1

etape "3. reconstruction au dernier segment archivé (génération 2)"
livrer reconstruction-g2 --reconstruire || echec "reconstruction (journal : $R/reconstruction-g2.txt)"
grep -q "entrées restaurées : $N_A (consignées : $N_A)" "$R/reconstruction-g2.txt" \
  || { grep 'entrées restaurées' "$R/reconstruction-g2.txt"; echec "la base restaurée n'a pas le nombre d'entrées consigné avant la destruction"; }
grep -q "OpenBao restauré : descellé par les parts de l'instantané" "$R/reconstruction-g2.txt" || echec "OpenBao non restauré avant la base"
[ "$(cat "$K/restaurable")" = 2 ] && [ "$(cut -f1 "$K/origine-g2")" = 1 ] || echec "génération 2 non restaurée depuis la 1, ou non restaurable"
echo "  A intacte, $N_A entrées, comme avant la destruction ; génération 2 restaurée depuis la 1"

etape "4. preuve B, puis C écrite après l'instant de B"
livrer preuve-b --preuve || echec "preuve B"
preuve; B="$P_ID"; N_B="$P_N"; INSTANT_B="$P_INSTANT"; cp "$K/preuve" "$T/preuve-b"
sleep 2
livrer preuve-c --preuve || echec "écriture de C"
preuve; C="$P_ID"; cp "$T/preuve-b" "$K/preuve"
echo "  B = $B ($N_B entrées, instant $INSTANT_B) ; C = $C, écrite après"
detruire_poste 2

etape "5. reconstruction à l'instant de B (génération 3, depuis la 2)"
livrer reconstruction-g3 --reconstruire --instant "$INSTANT_B" || echec "reconstruction à un instant (journal : $R/reconstruction-g3.txt)"
grep -q "entrées restaurées : $N_B (consignées : $N_B)" "$R/reconstruction-g3.txt" || echec "restauration à l'instant de B : nombre d'entrées différent"
livrer relire-c --relire "$C" absente || echec "C, écrite après l'instant restauré, est présente"
[ "$(cut -f1 "$K/origine-g3")" = 2 ] || echec "génération 3 non restaurée depuis la 2"
echo "  B intacte, $N_B entrées ; C absente"

echo ""
echo "reconstruction: 🟢 depuis un poste sans grappe : OpenBao puis base restaurés depuis le Garage de sauvegarde hors de la grappe, chaîne relue intacte par l'OS, même nombre d'entrées (génération 2) ; restauration à un instant depuis une base restaurée : une proposition de moins (génération 3) (rapports : $R)."
