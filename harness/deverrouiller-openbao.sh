#!/usr/bin/env bash
# Déverrouille OpenBao sur poste-k3d (story 4.3). Sans KMS sur le poste, OpenBao redémarre scellé :
# ce script lit les parts de déverrouillage, chiffrées par age vers la clé de TEST de la zone 2, dans
# un fichier local ignoré par git (deploiement/poste-k3d/local/), et les donne à OpenBao par l'entrée
# standard (jamais en argument, jamais à l'écran). Suit la RFC : une clé de récupération chiffrée
# avec age, un associé suffit. En production, Sluis prévoit le déverrouillage automatique par le KMS
# d'OVHcloud (Sluis ADR-017 § 7) : écart de substrat, noté dans docs/pilotage/attente-terrain.md.
#
# Usage : KUBECONFIG=… bash harness/deverrouiller-openbao.sh [--initialiser]
#   --initialiser  premier démarrage à vide : initialise (une part, seuil 1, clé de test) et range
#                  parts et jeton racine chiffrés par age ; refuse si OpenBao est déjà initialisé.
# Sortie 0 : OpenBao initialisé et descellé. Aucune part ni aucun jeton n'est jamais affiché.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
L="${KZ_LOCAL:-$KZ_RACINE/deploiement/poste-k3d/local}"
CLE="$L/cle-age-test-zone-2.txt"; PARTS="$L/parts-openbao.age"
NS=confiance; POD=openbao-0
for o in kubectl age age-keygen python3; do command -v "$o" >/dev/null || { echo "openbao: 🔴 $o absent"; exit 1; }; done
[ -f "$CLE" ] || { echo "openbao: 🔴 clé age de test absente ($CLE)"; exit 1; }

etat() {  # imprime « initialise scelle » (true/false) ; `bao status` sort en 2 quand scellé
  { kubectl -n "$NS" exec "$POD" -- bao status -format=json 2>/dev/null || true; } \
    | python3 -c 'import json,sys; d=json.load(sys.stdin); print(str(d["initialized"]).lower(), str(d["sealed"]).lower())'
}
e="$(etat)" || { echo "openbao: 🔴 état illisible (pod $NS/$POD démarré ?)"; exit 1; }
init="${e% *}"; scelle="${e#* }"

if [ "${1:-}" = "--initialiser" ]; then
  [ "$init" = false ] || { echo "openbao: 🔴 déjà initialisé : rien n'est réécrit"; exit 1; }
  mkdir -p "$L"; chmod 700 "$L"
  # La sortie de l'initialisation va droit au chiffrement : elle ne touche jamais le disque en clair.
  kubectl -n "$NS" exec "$POD" -- bao operator init -key-shares=1 -key-threshold=1 -format=json \
    | age -r "$(age-keygen -y "$CLE")" -o "$PARTS" || { echo "openbao: 🔴 initialisation"; exit 1; }
  chmod 600 "$PARTS"; echo "  initialisé : une part (seuil 1), chiffrée par age dans $PARTS"
  init=true; scelle=true
fi
[ "$init" = true ] || { echo "openbao: 🔴 non initialisé (premier démarrage : --initialiser)"; exit 1; }
if [ "$scelle" = true ]; then
  [ -f "$PARTS" ] || { echo "openbao: 🔴 parts de déverrouillage absentes ($PARTS)"; exit 1; }
  age -d -i "$CLE" "$PARTS" \
    | python3 -c 'import json,sys; print(json.load(sys.stdin)["unseal_keys_b64"][0])' \
    | kubectl -n "$NS" exec -i "$POD" -- bao write -format=json sys/unseal key=- >/dev/null \
    || { echo "openbao: 🔴 descellement refusé"; exit 1; }
fi
[ "$(etat)" = "true false" ] || { echo "openbao: 🔴 toujours scellé"; exit 1; }
echo "openbao: 🟢 initialisé et descellé."
