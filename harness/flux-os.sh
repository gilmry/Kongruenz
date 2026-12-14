# shellcheck shell=bash
# Flux critiques contre l'OS LIVRÉ (story 4.5b), sourcé par harness/livrer-local.sh après le smoke.
# Il faut les fonctions de harness/terrain-lever.sh (sec, lire_royaume, bao_racine), $L, $T et
# KUBECONFIG de la grappe. Les valeurs fictives du royaume passent par l'environnement du seul
# processus python (harness/flux-os.py) ; aucune n'est affichée.
#
# flux_os <adresse OS> <adresse Keycloak> : flux 1, 2, 4, 5 et révocation par HTTP ; flux 3 par une
# retouche de superutilisateur sur une proposition fraîche (rompue), restaurée aussitôt (intacte) ;
# persistance lue dans os-pg ; A-9 : OpenBao scellé → 503 signataire_indisponible et rien d'écrit,
# puis descellé (toujours, même sur échec). 0 si tout tient.
# flux_py <adresse OS> <adresse Keycloak> <étape…> : harness/flux-os.py avec les valeurs fictives du
# royaume, lues dans la grappe (story 4.6 : ecrire, relire, absente).
flux_py() {
  local os="$1" kc="$2"; shift 2
  KZ_OS="$os" KZ_KC="$kc" KZ_ROYAUME=kongruenz-tranche \
    KZ_MDP_1="$(lire_royaume mot-de-passe-personne-1)" KZ_MDP_2="$(lire_royaume mot-de-passe-personne-2)" \
    KZ_SECRET_AGENT="$(lire_royaume secret-agent)" timeout 180 python3 "$KZ_RACINE/harness/flux-os.py" "$@"
}

flux_os() {
  local os="$1" kc="$2" py="$KZ_RACINE/harness/flux-os.py" p3 primaire orig n_avant n_apres r=0 canari
  # Story 4.7 : un marqueur fictif tiré à chaque rejeu, envoyé dans une charge hors forme ; lui et les
  # jetons émis sont cherchés ensuite dans les journaux (harness/journaux-propres.sh).
  canari="kz-canari-$(od -An -N8 -tx1 /dev/urandom | tr -d ' \n')"
  ( umask 077; printf 'marqueur envoyé dans une charge\t%s\n' "$canari" >> "$T/canaris" )
  lancer_flux() {
    KZ_OS="$os" KZ_KC="$kc" KZ_ROYAUME=kongruenz-tranche KZ_JETONS="$T/jetons" KZ_CANARI="$canari" \
      KZ_MDP_1="$(lire_royaume mot-de-passe-personne-1)" KZ_MDP_2="$(lire_royaume mot-de-passe-personne-2)" \
      KZ_SECRET_AGENT="$(lire_royaume secret-agent)" timeout 180 python3 "$py" "$@"
  }
  primaire="$(kubectl -n donnees get pod -l cnpg.io/cluster=os-pg,cnpg.io/instanceRole=primary -o jsonpath='{.items[0].metadata.name}')"
  [ -n "$primaire" ] || { echo "flux: 🔴 primaire de os-pg introuvable"; return 1; }
  sql() { kubectl -n donnees exec -i "$primaire" -c postgres -- psql -U postgres -d kongruenz -v ON_ERROR_STOP=1 -qtA -c "$1"; }

  lancer_flux flux | tee "$T/flux.out" || return 1
  p3="$(awk '/^PROPOSITION-FLUX-3 / {print $2}' "$T/flux.out")"
  [[ "$p3" =~ ^[0-9a-f-]{36}$ ]] || { echo "flux: 🔴 proposition du flux 3 absente"; return 1; }

  echo "▶ flux 3 : une retouche en base rompt la chaîne (superutilisateur, flux dédié, restaurée)"
  orig="$(sql "SELECT encode(charge, 'hex') FROM audit_entrees WHERE flux_type = 'associe.rfc' AND flux_id = '$p3' AND version = 1")"
  [ -n "$orig" ] || { echo "flux: 🔴 entrée du flux 3 absente de os-pg"; return 1; }
  sql "UPDATE audit_entrees SET charge = charge || '\\x00'::bytea WHERE flux_type = 'associe.rfc' AND flux_id = '$p3' AND version = 1" >/dev/null \
    || { echo "flux: 🔴 retouche refusée"; return 1; }
  lancer_flux verifier "$p3" rompue || r=1
  sql "UPDATE audit_entrees SET charge = decode('$orig', 'hex') WHERE flux_type = 'associe.rfc' AND flux_id = '$p3' AND version = 1" >/dev/null \
    || { echo "flux: 🔴 restauration de l'entrée retouchée"; return 1; }
  lancer_flux verifier "$p3" intacte || r=1
  [ "$r" = 0 ] || return 1

  echo "▶ persistance : faits écrits dans os-pg, signés par OpenBao transit"
  sql "SELECT count(*) || ' entrées ; clés : ' || string_agg(DISTINCT cle_id, ', ') FROM audit_entrees" | sed 's/^/  ✓ /'
  [ "$(sql "SELECT count(*) FROM audit_entrees WHERE cle_id NOT LIKE 'signature-audit-v%'")" = 0 ] \
    || { echo "flux: 🔴 une entrée signée hors de la clé de transit signature-audit"; return 1; }

  echo "▶ A-9 : OpenBao scellé, aucune commande acceptée, rien d'écrit"
  age -d -i "$L/cle-age-test-zone-2.txt" "$L/parts-openbao.age" | python3 -c 'import json,sys; assert json.load(sys.stdin)["unseal_keys_b64"]' \
    || { echo "flux: 🔴 parts de descellement illisibles : OpenBao n'est pas scellé"; return 1; }
  n_avant="$(sql "SELECT count(*) FROM audit_entrees")"
  bao_racine "bao operator seal" >/dev/null || { echo "flux: 🔴 scellement"; return 1; }
  lancer_flux signataire-absent || r=1
  n_apres="$(sql "SELECT count(*) FROM audit_entrees")"
  KZ_LOCAL="$L" bash "$KZ_RACINE/harness/deverrouiller-openbao.sh" >/dev/null || { echo "flux: 🔴 descellement après A-9"; return 1; }
  echo "  ✓ OpenBao descellé"
  [ "$n_avant" = "$n_apres" ] && echo "  ✓ rien d'écrit pendant le scellement ($n_avant entrées)" || { echo "flux: 🔴 $n_avant → $n_apres entrées pendant le scellement"; r=1; }
  pret_os "$os" 120 || r=1
  [ "$r" = 0 ] && echo "flux: 🟢 flux 1, 2, 3, 4, 5, révocation et A-9 prouvés contre l'OS livré"
  return "$r"
}
