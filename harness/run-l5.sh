#!/usr/bin/env bash
# Gate `l5` (story L.5, ADR-019, Sluis ADR-047 et ADR-048) : Sluis Lite de bout en bout sur
# poste-k3d. Lourd ; joué par ci.sh seulement si KONGRUENZ_TERRAIN=1, comme le terrain. Il joue
# contre la grappe LIVRÉE `kongruenz-livre` (harness/livrer-local.sh, puis
# harness/livrer-applications.sh) et n'en lève jamais une seconde (poste de 7 Go). Rouge si elle
# manque : un gate ne se saute pas en silence.
#
#   0. préalables : grappe livrée, OS `/pret`, application livrée (Kustomization
#      `application-<app>`), binaire `sluis` (KZ_SLUIS_BIN, défaut <KZ_SLUIS_DEPOT>/target/debug/sluis,
#      KZ_SLUIS_DEPOT défaut ../sluis ; construit par `cargo +1.98 build --bin sluis`), arbre propre ;
#   1. publication SANS déploiement du commit courant C (`livrer-applications.sh --publier`, story
#      L.5) : étiquette du commit seule, « dev » et la grappe inchangés ;
#   2. l'agent demandeur (`deploiement-agent`) dépose la demande <app> @ C ; personne-fictive-1
#      autorise : refusée sans la portée `deploiement:autoriser:dev`, acceptée avec (une demande
#      d'agent s'autorise par toute personne habilitée, L2-1) ;
#   3. `sluis executer-demande` (section [executant], `genre_source = "oci"`, délai 900 s, secret par
#      SLUIS_EXECUTANT_SECRET_FICHIER, copie du dépôt à C) : sortie 0 ; vue « appliquee », chaîne
#      intacte de 3 entrées ; la source vise l'étiquette C et l'épingle par empreinte ; Kustomization
#      prête, origine C ; HelmRelease prête sur la pile de C (E-12) ;
#   4. chemin rouge : un commit R jamais publié (commit vide dans une copie jetable, même arbre que
#      C) : sortie 2, motif `revision_introuvable` ; vue « echouee », chaîne intacte ; la source vise
#      R sans empreinte, ne revient pas à « dev », garde son artefact ; le dernier appliqué reste ;
#      l'application répond toujours ;
#   5. retour au vert : une nouvelle demande pour C, appliquée ; la grappe finit saine, épinglée sur C.
# Formes lues en grappe (L4b-13) consignées dans harness/rapports/l5/ (non versionné).
#
# Exécutant sur le poste : son PATH est fixe (/usr/local/bin:/usr/bin:/bin, Sluis) ; si `kubectl` n'y
# est pas exécutable (lien cassé de Docker Desktop sur ce poste, attente-l5 L5-3), il est posé à
# /usr/local/bin dans un espace de noms de montage privé (`unshare -rm`), pour ce seul processus.
# Réglages : KZ_L5_APPLICATION (carnet), KZ_L5_DELAI (900), KZ_L5_SANS_ROUGE=1 (étapes 4 et 5 sautées,
# dit « NON JOUÉ »).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
if [ -z "${KZ_L5_VERROUILLE:-}" ]; then
  export KZ_L5_VERROUILLE=1; mkdir -p "$(dirname "$KZ_VERROU")"
  verrouille nice -n 19 bash "${BASH_SOURCE[0]}" "$@"; exit $?
fi
echec() { echo "l5: 🔴 $*"; exit 1; }
etape() { echo ""; echo "▶ $*"; }
APP="${KZ_L5_APPLICATION:-carnet}"
DELAI="${KZ_L5_DELAI:-900}"
SLUIS_DEPOT="${KZ_SLUIS_DEPOT:-$(cd "$KZ_RACINE/.." && pwd)/sluis}"
SLUIS_BIN="${KZ_SLUIS_BIN:-$SLUIS_DEPOT/target/debug/sluis}"
export KZ_INSTANCE=livre KZ_GRAPPE=kongruenz-livre KZ_REGISTRE=kongruenz-registre-livre KZ_REGISTRE_PORT=5112
export KZ_PORTS_HOTE="31080 31081 31082" KZ_SAUVEGARDES_PORT=13931
D="$KZ_RACINE/deploiement"; source "$D/versions.env"
source "$KZ_RACINE/harness/terrain-lever.sh"
source "$KZ_RACINE/harness/smoke-os.sh"
L="$KZ_RACINE/deploiement/poste-k3d/local/livre"
export KUBECONFIG="$L/kubeconfig"
OS="http://127.0.0.1:$(port_hote 30081)"; KC="http://127.0.0.1:$(port_hote 30080)"
R="$KZ_RACINE/harness/rapports/l5"; mkdir -p "$R"
T="$(mktemp -d)"; chmod 700 "$T"; VEILLE=""
trap '[ -n "$VEILLE" ] && kill "$VEILLE" 2>/dev/null; rm -rf "$T"' EXIT
[[ "$DELAI" =~ ^[0-9]+$ ]] && [ "$DELAI" -ge 900 ] || echec "KZ_L5_DELAI=$DELAI : 900 s au moins (les Kustomizations déclarent timeout: 15m, fiche n° 3)"

etape "0. préalables"
for o in k3d kubectl python3 git curl unshare; do command -v "$o" >/dev/null || echec "$o absent"; done
[ -x "$SLUIS_BIN" ] || echec "binaire sluis absent ($SLUIS_BIN) : cargo +1.98 build --bin sluis dans $SLUIS_DEPOT"
grappe_existe "$KZ_GRAPPE" || echec "grappe $KZ_GRAPPE absente : bash harness/livrer-local.sh, puis harness/livrer-applications.sh"
[ -s "$KUBECONFIG" ] || echec "kubeconfig de la livraison absent ($KUBECONFIG)"
pret_os "$OS" 60 >/dev/null || echec "OS livré non prêt ($OS/pret)"
kubectl -n flux-system get kustomization "application-$APP" >/dev/null 2>&1 || echec "$APP non livrée : bash harness/livrer-applications.sh"
[ -z "$(git -C "$KZ_RACINE" status --porcelain)" ] || echec "arbre modifié : la demande porte sur un commit propre"
C="$(git -C "$KZ_RACINE" rev-parse HEAD)"
LIVREES=(); for a in taginy carnet; do kubectl -n flux-system get kustomization "application-$a" >/dev/null 2>&1 && LIVREES+=("$a"); done
echo "  commit $C ; application $APP ; livrées : ${LIVREES[*]} ; sluis $("$SLUIS_BIN" --version 2>/dev/null | head -1)"

# Secrets fictifs lus dans la grappe, passés par l'environnement du seul processus python, ou par un
# fichier 600 pour l'exécutant ; jamais affichés ni écrits ailleurs.
py() {
  KZ_OS="$OS" KZ_KC="$KC" KZ_ROYAUME=kongruenz-tranche \
    KZ_MDP_1="$(lire_royaume mot-de-passe-personne-1)" KZ_MDP_2="$(lire_royaume mot-de-passe-personne-2)" \
    KZ_SECRET_AGENT_DEPLOIEMENT="$(sec confiance royaume-deploiement secret-agent-demandeur)" \
    timeout 180 python3 "$KZ_RACINE/harness/flux-os.py" "$@"
}
( umask 077; sec confiance royaume-deploiement secret-executant >"$T/executant.secret" ) && [ -s "$T/executant.secret" ] \
  || echec "secret du client deploiement-executant illisible dans la grappe"
cp "$KUBECONFIG" "$T/kubeconfig"; chmod 600 "$T/kubeconfig"
objet() { kubectl -n "$1" get "$2" "$3" -o json >"$4" || echec "lecture de $2/$3"; }
etat_flux() {  # <préfixe> : source, Kustomization et HelmRelease de l'application
  objet flux-system ocirepository applications "$T/$1-source.json"
  objet flux-system kustomization "application-$APP" "$T/$1-ks.json"
  objet "$APP" helmrelease "$APP" "$T/$1-hr.json"
}
copie() {  # <dossier> <commit> : copie locale du dépôt, HEAD détaché au commit (Sluis L4-5)
  git clone --quiet --no-checkout "$KZ_RACINE" "$1" && git -C "$1" -c advice.detachedHead=false checkout --quiet --detach "$2" \
    || echec "copie du dépôt au commit $2"
}
configurer() {  # <copie> : sluis.toml de l'exécutant (aucun secret)
  cat >"$T/sluis.toml" <<EOF
[executant]
substrat = "poste-k3d"
kongruenz = "$OS"
jeton_url = "$KC/realms/kongruenz-tranche/protocol/openid-connect/token"
client_id = "deploiement-executant"
kubeconfig = "$T/kubeconfig"
delai_reconciliation_secondes = $DELAI

[executant.applications.$APP]
depot = "$1"
genre_source = "oci"
source = "applications"
kustomization = "application-$APP"
EOF
}
KUBECTL_DIRECT=""; for b in /usr/local/bin/kubectl /usr/bin/kubectl /bin/kubectl; do [ -x "$b" ] && KUBECTL_DIRECT=1; done
executer() {  # <demande> <journal> : sluis executer-demande, PATH fixe de Sluis ; rend son code
  local env=(env -i HOME="$HOME" SLUIS_CONFIG="$T/sluis.toml" SLUIS_EXECUTANT_SECRET_FICHIER="$T/executant.secret")
  if [ -n "$KUBECTL_DIRECT" ]; then
    timeout $((DELAI + 300)) "${env[@]}" "$SLUIS_BIN" executer-demande "$1" >"$2" 2>&1
  else
    mkdir -p "$T/bin" && cp "$(command -v kubectl)" "$T/bin/kubectl"
    timeout $((DELAI + 300)) unshare -rm sh -c 'mount --bind "$1" /usr/local/bin && shift && exec "$@"' _ \
      "$T/bin" "${env[@]}" "$SLUIS_BIN" executer-demande "$1" >"$2" 2>&1
  fi
}
veille() {  # <journal> : chaque forme de la source pendant l'exécution (L4b-13)
  kubectl -n flux-system get ocirepository applications --watch \
    -o jsonpath='{.metadata.generation}|{.spec.ref}|{.status.artifact.revision}|{.status.lastHandledReconcileAt}{"\n"}' >"$1" 2>/dev/null &
  VEILLE=$!
}
demande_autorisee() {  # <commit> → DEMANDE (variable)
  py deploiement-demander "$APP" "$1" | tee "$T/demande.out" | grep -v '^DEMANDE ' || echec "demande de l'agent"
  DEMANDE="$(awk '/^DEMANDE / {print $2}' "$T/demande.out")"
  [[ "$DEMANDE" =~ ^[0-9a-f-]{36}$ ]] || echec "identifiant de demande absent"
  py deploiement-autoriser "$DEMANDE" 1 || echec "consentement de personne-fictive-1"
  echo "  demande $DEMANDE autorisée par personne-fictive-1"
}

etape "1. publication sans déploiement du commit $C"
etat_flux avant
bash "$KZ_RACINE/harness/livrer-applications.sh" --publier "${LIVREES[@]}" >"$R/publication.txt" 2>&1 \
  || { tail -5 "$R/publication.txt"; echec "publication sans déploiement (journal : $R/publication.txt)"; }
tail -1 "$R/publication.txt" | sed 's/^/  /'
sleep 75  # plus que l'intervalle de la source (1 min) : si « dev » avait bougé, Flux l'aurait suivi
objet flux-system kustomization "application-$APP" "$T/publie-ks.json"
python3 "$KZ_RACINE/harness/l5-constat.py" inchange "$T/avant-ks.json" "$T/publie-ks.json" || echec "la publication a déployé"
BASE="$(sed -n 's/^version: *//p' "$D/applicatif/piles/$APP/Chart.yaml")"
VERSION="$(version_pile "$BASE" "x@sha1:$C")"

etape "2. demande de l'agent, consentement nommé"
demande_autorisee "$C"; D1="$DEMANDE"

etape "3. sluis executer-demande $D1 (délai $DELAI s)"
copie "$T/depot-c" "$C"; configurer "$T/depot-c"
veille "$R/source-vert.txt"
executer "$D1" "$R/executant-vert.txt"; s=$?
kill "$VEILLE" 2>/dev/null; VEILLE=""
sed 's/^/  sluis : /' "$R/executant-vert.txt" | tail -3
[ "$s" = 0 ] || echec "sluis executer-demande : sortie $s, attendu 0 (journal : $R/executant-vert.txt)"
py deploiement-etat "$D1" appliquee 3 || echec "vue ou chaîne de la demande appliquée"
kubectl -n "$APP" wait helmrelease "$APP" --for=condition=Ready --timeout=600s >/dev/null || echec "HelmRelease $APP non prête"
etat_flux vert
python3 "$KZ_RACINE/harness/l5-constat.py" applique "$T/vert-source.json" "$T/vert-ks.json" "$T/vert-hr.json" "$C" "$VERSION" \
  || echec "constat de l'application de $C"
python3 - "$T/vert-source.json" "$T/vert-ks.json" >"$R/formes.txt" <<'PY'
import json, sys
s, k = (json.load(open(p)) for p in sys.argv[1:])
a = s["status"]["artifact"]
print("source.spec.ref =", json.dumps(s["spec"]["ref"]))
print("source.status.artifact.revision =", a.get("revision"))
print("source.status.artifact.metadata =", json.dumps(a.get("metadata")))
print("source.status.lastHandledReconcileAt =", s["status"].get("lastHandledReconcileAt"))
print("ks.status.lastAppliedRevision =", k["status"].get("lastAppliedRevision"))
print("ks.status.lastAppliedOriginRevision =", k["status"].get("lastAppliedOriginRevision"))
print("ks.status.lastHandledReconcileAt =", k["status"].get("lastHandledReconcileAt"))
PY
sed 's/^/  /' "$R/formes.txt"

if [ "${KZ_L5_SANS_ROUGE:-}" = 1 ]; then
  echo ""; echo "▷ chemin rouge : NON JOUÉ (KZ_L5_SANS_ROUGE=1)"
  echo ""; echo "l5: 🟢 $APP @ $C déployée après un consentement nommé, chaîne vérifiée par rejeu (demande $D1) ; chemin rouge NON JOUÉ"
  exit 0
fi

etape "4. chemin rouge : un commit jamais publié"
copie "$T/depot-r" "$C"
git -C "$T/depot-r" -c user.name=l5 -c user.email=l5@exemple.invalid commit --quiet --allow-empty -m "L.5 : commit jamais publié" \
  || echec "commit jetable"
RC="$(git -C "$T/depot-r" rev-parse HEAD)"
echo "  commit sans étiquette : $RC (copie jetable, même arbre que $C)"
demande_autorisee "$RC"; D2="$DEMANDE"
configurer "$T/depot-r"
etat_flux rouge-avant
veille "$R/source-rouge.txt"
executer "$D2" "$R/executant-rouge.txt"; s=$?
kill "$VEILLE" 2>/dev/null; VEILLE=""
sed 's/^/  sluis : /' "$R/executant-rouge.txt" | tail -3
[ "$s" = 2 ] || echec "sluis executer-demande : sortie $s, attendu 2 (échec constaté)"
grep -q revision_introuvable "$R/executant-rouge.txt" || echec "motif revision_introuvable absent du compte rendu"
py deploiement-etat "$D2" echouee 3 || echec "vue ou chaîne de la demande échouée"
etat_flux rouge-apres
python3 "$KZ_RACINE/harness/l5-constat.py" rouge "$T/rouge-avant-source.json" "$T/rouge-apres-source.json" \
  "$T/rouge-avant-ks.json" "$T/rouge-apres-ks.json" "$RC" || echec "constat du chemin rouge"
kubectl -n "$APP" wait helmrelease "$APP" --for=condition=Ready --timeout=60s >/dev/null && echo "  ✓ $APP toujours prête" \
  || echec "$APP n'est plus prête après le chemin rouge"

etape "5. retour au vert : nouvelle demande pour $C"
demande_autorisee "$C"; D3="$DEMANDE"
configurer "$T/depot-c"
executer "$D3" "$R/executant-retour.txt"; s=$?
sed 's/^/  sluis : /' "$R/executant-retour.txt" | tail -2
[ "$s" = 0 ] || echec "retour au vert : sortie $s, attendu 0"
py deploiement-etat "$D3" appliquee 3 || echec "vue de la demande de retour"
etat_flux fin
python3 "$KZ_RACINE/harness/l5-constat.py" applique "$T/fin-source.json" "$T/fin-ks.json" "$T/fin-hr.json" "$C" "$VERSION" \
  || echec "constat du retour au vert"

printf 'commit\t%s\nverte\t%s\nrouge\t%s\t%s\nretour\t%s\n' "$C" "$D1" "$D2" "$RC" "$D3" >"$R/demandes.txt"
echo ""
echo "l5: 🟢 $APP @ $C déployée après un consentement nommé, chaîne vérifiée par rejeu (demande $D1) ; commit sans étiquette → revision_introuvable, source gardée hors de « dev », dernier artefact en place (demande $D2) ; retour au vert (demande $D3). Rapports : $R"
