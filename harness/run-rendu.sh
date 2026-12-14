#!/usr/bin/env bash
# Gate `rendu` (story 4.2, DoD 4), sans grappe : rend toutes les instances substrat × environnement
# du terrain (ADR-018) et juge le rendu, pas les gabarits.
#   1. sources : un OS n'écrit que des appels au socle (aucune redéfinition de `socle.*`) ;
#   2. pile Helm : chaque substrat × environnement, garde-fous de l'architecture § 5 ;
#   3. surcharges par la pile (`os-associe:` et `global:`) : refusées par le socle ou au rendu ;
#   4. plomberie Kustomize : chaque environnement × substrat × zone, refus par défaut, DNS, et
#      chaque ouverture égale à sa déclaration dans deploiement/plomberie/flux.yaml ;
#   5. OS fautifs (deploiement/tests/os-fautifs/) : chacun refusé, avec exactement les codes de son
#      fichier `attendu` ; OS conformes (deploiement/tests/os-conformes/) : acceptés ;
#   6. autotest : chaque règle du contrôle, mutée seule sur un rendu conforme, rougit ;
#   7. applications d'essai (story D.1) : chaque pile d'application rendue et jugée comme celle de
#      l'OS sur chaque substrat × environnement, sa plomberie jugée à part (`--application`), son
#      instance poste-k3d × dev construite, et l'autotest de sa plomberie.
# Tout se joue sur une copie jetable : `helm dependency build` n'écrit rien dans l'arbre.
# Dépendances : helm, kustomize, python3 + PyYAML. Versions attendues : deploiement/versions.env.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
D0="$KZ_RACINE/deploiement"
[ -d "$D0" ] || { echo "rendu: 🔴 $D0 absent"; exit 1; }
for o in helm kustomize python3; do command -v "$o" >/dev/null || { echo "rendu: 🔴 $o absent"; exit 1; }; done
python3 -c 'import yaml' 2>/dev/null || { echo "rendu: 🔴 PyYAML absent"; exit 1; }

T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
cp -r "$D0" "$T/d"; D="$T/d"
V="$D/tests/verifier_rendu.py"; FLUX="$D/plomberie/flux.yaml"
rouges=0; verts=0
ko() { echo "  🔴 $*"; rouges=$((rouges + 1)); }
ok() { verts=$((verts + 1)); [ -n "${KZ_RENDU_BAVARD:-}" ] && echo "  🟢 $*"; return 0; }

# Versions : un écart n'est qu'un avertissement (le rendu ne dépend pas du correctif de l'outil).
source "$D/versions.env"
hv="$(helm version --template '{{.Version}}' 2>/dev/null)"; kv="$(kustomize version 2>/dev/null)"
[ "$hv" = "$HELM_VERSION" ] || echo "  ⚠ helm $hv, épinglé $HELM_VERSION (versions.env)"
[ "$kv" = "$KUSTOMIZE_VERSION" ] || echo "  ⚠ kustomize $kv, épinglé $KUSTOMIZE_VERSION (versions.env)"

# Dépendances locales (file://) seulement : aucun accès réseau.
construire() { helm dependency build "$1" >"$T/dep.log" 2>&1 || { ko "helm dependency build $1 : $(tail -1 "$T/dep.log")"; return 1; }; }
A="$D/applicatif"
construire "$A/os-associe" && construire "$A/piles/tranche"
# Applications d'essai (D.1) : leurs charts de niveau 1, puis leurs piles.
APPS="taginy carnet"
for c in "$A"/applications/*/*/Chart.yaml; do construire "$(dirname "$c")"; done
for a in $APPS; do construire "$A/piles/$a"; done
for c in "$D"/tests/os-conformes/*/; do construire "$c"; done
# Un OS fautif peut être refusé dès `helm dependency build` (dépendance invalide) : c'est un refus
# de plus, noté `dependance-refusee` et comparé à son fichier `attendu` comme les autres.
for c in "$D"/tests/os-fautifs/*/; do helm dependency build "$c" >"$T/dep.log" 2>&1 || : >"$c/.dependance-refusee"; done

echo "▶ sources des charts"
charts=()
while IFS= read -r f; do
  c="$(dirname "$f")"
  grep -q '^type: library' "$f" && [ "$(basename "$c")" = socle ] && continue
  case "$c" in "$D"/tests/os-fautifs/*) continue ;; esac
  charts+=("$c")
done < <(find "$A" "$D/tests/os-conformes" -name Chart.yaml -not -path '*/charts/*' | sort)
if s="$(python3 "$V" source "${charts[@]}")"; then ok "sources : ${#charts[@]} charts"; else ko "sources :"; echo "$s" | sed 's/^/     /'; fi

echo "▶ pile Helm, substrat × environnement (tranche, puis chaque application)"
for pile in tranche $APPS; do
  ns=os; [ "$pile" = tranche ] || ns="$pile"
  for sf in "$A"/substrats/*.yaml; do
    for ef in "$A"/environnements/*.yaml; do
      i="$pile : $(basename "$sf" .yaml) × $(basename "$ef" .yaml)"
      if ! helm template kz "$A/piles/$pile" -n "$ns" -f "$sf" -f "$ef" >"$T/r.yaml" 2>"$T/err"; then
        ko "$i : rendu impossible : $(grep -m1 Error "$T/err")"; continue
      fi
      if s="$(python3 "$V" helm "$T/r.yaml")"; then ok "$i"; else ko "$i :"; echo "$s" | sed 's/^/     /'; fi
    done
  done
done

echo "▶ surcharges par la pile (chaque substrat × environnement)"
# Une clé inconnue imbriquée, venue de la pile ou de `global`, doit échouer au rendu avec son code.
for sf in "$A"/substrats/*.yaml; do
  for ef in "$A"/environnements/*.yaml; do
    i="$(basename "$sf" .yaml) × $(basename "$ef" .yaml)"
    for s in 'os-associe.conteneur.securityContext.privileged=true' 'os-associe.securite.privilegie=true' \
             'global.securityContext.privileged=true' 'os-associe.ressources.limites.gpu=1'; do
      if helm template kz "$A/piles/tranche" -n os -f "$sf" -f "$ef" --set "$s" >/dev/null 2>"$T/err"; then
        ko "$i --set $s : rendu accepté"
      elif grep -q '\[socle:valeur-inconnue\]' "$T/err"; then ok "$i --set $s"
      else ko "$i --set $s : refusé pour une autre raison : $(grep -m1 Error "$T/err")"; fi
    done
    # Une valeur permise mais qui desserre un garde-fou passe le socle et rougit au contrôle.
    helm template kz "$A/piles/tranche" -n os -f "$sf" -f "$ef" --set os-associe.securite.utilisateur=0 >"$T/r.yaml" 2>/dev/null
    s="$(python3 "$V" helm "$T/r.yaml")"
    if grep -q '^REFUS racine ' <<<"$s"; then ok "$i utilisateur 0"; else ko "$i --set os-associe.securite.utilisateur=0 : non refusé"; fi
  done
done

echo "▶ surcharges des piles d'application (chaque substrat × environnement, chaque chart)"
for pile in $APPS; do
  charts_pile="$(python3 -c 'import yaml,sys; print(" ".join(d["name"] for d in yaml.safe_load(open(sys.argv[1]))["dependencies"]))' "$A/piles/$pile/Chart.yaml")"
  for sf in "$A"/substrats/*.yaml; do
    for ef in "$A"/environnements/*.yaml; do
      i="$pile : $(basename "$sf" .yaml) × $(basename "$ef" .yaml)"
      for ch in $charts_pile; do
        for s in "$ch.conteneur.securityContext.privileged=true" "$ch.securite.privilegie=true" "$ch.ressources.limites.gpu=1"; do
          if helm template kz "$A/piles/$pile" -n "$pile" -f "$sf" -f "$ef" --set "$s" >/dev/null 2>"$T/err"; then
            ko "$i --set $s : rendu accepté"
          elif grep -q '\[socle:valeur-inconnue\]' "$T/err"; then ok "$i --set $s"
          else ko "$i --set $s : refusé pour une autre raison : $(grep -m1 Error "$T/err")"; fi
        done
        helm template kz "$A/piles/$pile" -n "$pile" -f "$sf" -f "$ef" --set "$ch.securite.utilisateur=0" >"$T/r.yaml" 2>/dev/null
        s="$(python3 "$V" helm "$T/r.yaml")"
        if grep -q '^REFUS racine ' <<<"$s"; then ok "$i $ch utilisateur 0"; else ko "$i --set $ch.securite.utilisateur=0 : non refusé"; fi
      done
      if helm template kz "$A/piles/$pile" -n "$pile" -f "$sf" -f "$ef" --set 'global.securityContext.privileged=true' >/dev/null 2>"$T/err"; then
        ko "$i --set global.securityContext.privileged=true : rendu accepté"
      elif grep -q '\[socle:valeur-inconnue\]' "$T/err"; then ok "$i global"
      else ko "$i global : refusé pour une autre raison : $(grep -m1 Error "$T/err")"; fi
    done
  done
done

echo "▶ plomberie Kustomize, environnement × substrat × zone"
for z in "$D"/plomberie/environnements/*/*/zone-*; do
  sub="$(basename "$(dirname "$z")")"; n="${z##*-}"; i="${z#"$D"/plomberie/environnements/}"
  if ! kustomize build "$z" >"$T/p.yaml" 2>"$T/err"; then ko "$i : $(head -1 "$T/err")"; continue; fi
  if s="$(python3 "$V" plomberie "$T/p.yaml" --flux "$FLUX" --substrat "$sub" --zone "$n")"; then
    ok "$i"; nr="$(grep -c '^NON RENDU' <<<"$s")"; [ "$nr" -gt 0 ] && echo "  ⚠ $i : $nr flux entre zones non rendus (arrêt A-3)"
  else ko "$i :"; grep '^REFUS' <<<"$s" | sed 's/^/     /'; fi
done

echo "▶ plomberie des applications, environnement × substrat × application"
for z in "$D"/plomberie/environnements/*/*/application-*; do
  sub="$(basename "$(dirname "$z")")"; app="${z##*/application-}"; i="${z#"$D"/plomberie/environnements/}"
  if ! kustomize build "$z" >"$T/p.yaml" 2>"$T/err"; then ko "$i : $(head -1 "$T/err")"; continue; fi
  if s="$(python3 "$V" plomberie "$T/p.yaml" --flux "$FLUX" --substrat "$sub" --application "$app")"; then ok "$i"
  else ko "$i :"; grep '^REFUS' <<<"$s" | sed 's/^/     /'; fi
done
# Chaque application déclarée a ses instances, et chaque instance une application déclarée.
decl_apps="$(python3 -c 'import yaml,sys; print(" ".join(sorted((yaml.safe_load(open(sys.argv[1])).get("applications") or {}))))' "$FLUX")"
inst_apps="$(find "$D"/plomberie/environnements -maxdepth 3 -type d -name 'application-*' | sed 's|.*/application-||' | sort -u | paste -sd' ')"
if [ "$decl_apps" = "$(tr ' ' '\n' <<<"$APPS" | sort | paste -sd' ')" ] && [ "$decl_apps" = "$inst_apps" ]; then ok "applications : déclarées = instances = piles ($decl_apps)"
else ko "applications : flux.yaml « $decl_apps », instances « $inst_apps », piles « $APPS »"; fi

echo "▶ instance poste-k3d × dev de chaque application (Flux)"
for a in $APPS; do
  I="$A/applications/$a/poste-k3d-dev"
  if kustomize build --load-restrictor LoadRestrictionsNone "$I" >"$T/i.yaml" 2>"$T/err"; then ok "kustomize build $a/poste-k3d-dev"
  else ko "kustomize build $a/poste-k3d-dev : $(tail -1 "$T/err")"; continue; fi
  # La pile avec les valeurs de l'instance (adresses, images) : celles que Flux lui passera.
  if helm template kz "$A/piles/$a" -n "$a" -f "$A/substrats/poste-k3d.yaml" -f "$A/environnements/dev.yaml" \
       -f "$I/instance.yaml" -f "$I/image.yaml" >"$T/r.yaml" 2>"$T/err" && s="$(python3 "$V" helm "$T/r.yaml")"; then
    ok "$a : pile avec les valeurs de l'instance"
  else ko "$a : pile avec les valeurs de l'instance : $(grep -m1 Error "$T/err") $s"; fi
done

echo "▶ OS fautifs : refusés pour leur faute, et pour elle seule"
for c in "$D"/tests/os-fautifs/*/; do
  c="${c%/}"; nom="$(basename "$c")"
  [ -f "$c/attendu" ] || { ko "$nom : fichier attendu absent"; continue; }
  codes="$(python3 "$V" source "$c" | awk '/^REFUS/ {print $2}')"
  if [ -f "$c/.dependance-refusee" ]; then
    codes="$codes"$'\n'"dependance-refusee"
  elif helm template kz "$c" -n os >"$T/r.yaml" 2>"$T/err"; then
    codes="$codes"$'\n'"$(python3 "$V" helm "$T/r.yaml" | awk '/^REFUS/ {print $2}')"
  else
    codes="$codes"$'\n'"$(grep -o '\[socle:[a-z-]*\]' "$T/err" | tr -d '[]')"
    [ -n "$(grep -o '\[socle:[a-z-]*\]' "$T/err")" ] || codes="$codes"$'\n'"rendu-impossible"
  fi
  obtenu="$(sort -u <<<"$codes" | sed '/^$/d' | paste -sd' ')"
  attendu="$(sed '/^$/d' "$c/attendu" | sort -u | paste -sd' ')"
  if [ -z "$obtenu" ]; then ko "$nom : accepté (attendu : $attendu)"
  elif [ "$obtenu" = "$attendu" ]; then echo "  🟢 $nom refusé : $obtenu"; verts=$((verts + 1))
  else ko "$nom : refusé pour « $obtenu », attendu « $attendu »"; fi
done

echo "▶ OS conformes : acceptés"
for c in "$D"/tests/os-conformes/*/; do
  c="${c%/}"; nom="$(basename "$c")"
  if helm template kz "$c" -n os >"$T/r.yaml" 2>"$T/err" && python3 "$V" helm "$T/r.yaml" >"$T/s" && python3 "$V" source "$c" >>"$T/s"
  then echo "  🟢 $nom accepté"; verts=$((verts + 1)); else ko "$nom refusé : $(cat "$T/s" "$T/err" 2>/dev/null | head -3)"; fi
done

echo "▶ briques tierces (story 4.3) : manifestes officiels intacts, rendus, aucun secret versionné"
if ( cd "$D/applicatif/briques/keycloak-operateur/officiel" && sha256sum --quiet -c SHA256SUMS ) >/dev/null 2>&1; then
  ok "opérateur Keycloak : manifestes officiels conformes à leurs empreintes"
else ko "opérateur Keycloak : manifestes officiels modifiés (officiel/SHA256SUMS)"; fi
for k in applicatif/briques/techniques applicatif/briques/zone-1 applicatif/briques/zone-2 poste-k3d/flux-dev poste-k3d/flux-applications; do
  if kustomize build "$D/$k" >"$T/b.yaml" 2>"$T/err"; then ok "kustomize build $k"; else ko "kustomize build $k : $(tail -1 "$T/err")"; fi
done
# L'OS par Flux (story 4.5) : valeurs lues là où la pile est jugée (substrat, environnement), comme
# Flux les lit (`--load-restrictor LoadRestrictionsNone`) ; l'image y est une empreinte, jamais une
# étiquette seule.
k=applicatif/os/poste-k3d-dev
cat >"$T/os-flux.py" <<'PY'
import sys, yaml
docs = [d for d in yaml.safe_load_all(open(sys.argv[1])) if d]
cm = {d["metadata"]["name"]: yaml.safe_load(d["data"]["values.yaml"]) for d in docs if d["kind"] == "ConfigMap"}
hr = [d for d in docs if d["kind"] == "HelmRelease"]
assert len(hr) == 1 and [v["name"] for v in hr[0]["spec"]["valuesFrom"]] == \
    ["os-associe-valeurs-substrat", "os-associe-valeurs-environnement", "os-associe-valeurs-instance",
     "os-associe-valeurs-image"], "ordre des valeurs"
assert cm["os-associe-valeurs-substrat"] == yaml.safe_load(open(sys.argv[2] + "/substrats/poste-k3d.yaml")), "substrat"
assert cm["os-associe-valeurs-environnement"] == yaml.safe_load(open(sys.argv[2] + "/environnements/dev.yaml")), "environnement"
assert str(cm["os-associe-valeurs-image"]["os-associe"]["image"]["empreinte"]).startswith("sha256:"), "image sans empreinte"
svc = [d for d in docs if d["kind"] == "Service"]
assert all(s["metadata"].get("annotations", {}).get("kongruenz.coop/flux") for s in svc), "Service exposé sans flux déclaré"
PY
if kustomize build --load-restrictor LoadRestrictionsNone "$D/$k" >"$T/b.yaml" 2>"$T/err"; then
  if python3 "$T/os-flux.py" "$T/b.yaml" "$A"; then ok "kustomize build $k : valeurs du rendu, image par empreinte, exposition déclarée"; echo "  ✓ OS par Flux : valeurs du rendu, image par empreinte, exposition déclarée"
  else ko "kustomize build $k : valeurs, image ou exposition non conformes"; fi
else ko "kustomize build $k : $(tail -1 "$T/err")"; fi
# Contre-épreuve : une image par étiquette seule (empreinte vide) est refusée.
cp -r "$D/$k" "$T/os-sans-empreinte"; sed -i 's/empreinte: .*/empreinte: ""/' "$T/os-sans-empreinte/image.yaml"
sed -i "s|\.\./\.\./|$A/|g" "$T/os-sans-empreinte/kustomization.yaml"
kustomize build --load-restrictor LoadRestrictionsNone "$T/os-sans-empreinte" >"$T/b2.yaml" 2>/dev/null
if python3 "$T/os-flux.py" "$T/b2.yaml" "$A" 2>/dev/null; then ko "$k : une image sans empreinte passe"; else ok "$k : image sans empreinte refusée"; echo "  ✓ OS par Flux : image sans empreinte refusée"; fi
# Un Secret ne s'écrit jamais dans deploiement/ : les secrets d'amorçage sont tirés et chiffrés par
# SOPS au montage (deploiement/poste-k3d/secrets-dev.py), jamais versionnés.
secrets_ecrits="$(grep -rlE '^kind:[[:space:]]*Secret[[:space:]]*$' "$D" --include='*.yaml' --include='*.yml' 2>/dev/null | grep -v '/poste-k3d/local/' || true)"
if [ -z "$secrets_ecrits" ]; then ok "aucun Secret écrit dans deploiement/"; else ko "Secret écrit dans deploiement/ : $secrets_ecrits"; fi

echo "▶ autotest du contrôle (une mutation par règle)"
helm template kz "$A/piles/tranche" -n os -f "$A/substrats/poste-k3d.yaml" -f "$A/environnements/dev.yaml" >"$T/h.yaml" 2>/dev/null
# Zone 1 et zone 2 : les bouts ajoutés en 4.3 (API, espaces techniques) ne vivent qu'en zone 2 ; on
# exige que leurs mutations y aient bien été jouées (sinon un « sans objet » masquerait un trou).
for z in 1 2; do
  kustomize build "$D/plomberie/environnements/dev/poste-k3d/zone-$z" >"$T/p.yaml" 2>/dev/null
  if s="$(python3 "$V" autotest "$T/h.yaml" "$T/p.yaml" --flux "$FLUX" --substrat poste-k3d --zone "$z" 2>&1)"; then
    if [ "$z" = 1 ] && grep -q 'sauvegardes.*sans objet' <<<"$s"; then ko "autotest zone 1 : sortie vers le Garage de sauvegarde sans objet (ADR-020)"; fi
    if [ "$z" = 2 ] && grep -q 'bouts.*sans objet' <<<"$s"; then ko "autotest zone 2 : mutation des bouts sans objet"
    else ok "autotest zone $z"; tail -1 <<<"$s" | sed 's/^/  /'; fi
  else ko "autotest zone $z :"; grep -v '^autotest \[' <<<"$s" | sed 's/^/     /'; fi
done

for a in $APPS; do
  kustomize build "$D/plomberie/environnements/dev/poste-k3d/application-$a" >"$T/p.yaml" 2>/dev/null
  if s="$(python3 "$V" autotest-application "$T/p.yaml" --flux "$FLUX" --substrat poste-k3d --application "$a" 2>&1)"; then
    ok "autotest application $a"; tail -1 <<<"$s" | sed 's/^/  /'
  else ko "autotest application $a :"; grep -v '^autotest \[' <<<"$s" | sed 's/^/     /'; fi
done

echo ""
if [ "$rouges" -gt 0 ]; then echo "rendu: 🔴 $rouges écart(s), $verts vérification(s) verte(s)."; exit 1; fi
echo "rendu: 🟢 $verts vérifications vertes."
