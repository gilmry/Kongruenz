# shellcheck shell=bash
# Ni secret ni donnée personnelle dans les journaux et les métriques (story 4.7, FR-034, DoD 8),
# sourcé par harness/run-terrain.sh et harness/livrer-local.sh APRÈS le parcours complet
# (harness/flux-os.sh). Il faut KUBECONFIG de la grappe et $T (dossier temporaire de l'appelant).
#
# journaux_propres : relève les journaux de tous les pods de la grappe (et ceux du conteneur
# précédent après un redémarrage) et les métriques de l'exportateur de os-pg ; cherche chaque valeur
# des Secrets de la grappe, chaque jeton émis pendant le parcours ($T/jetons, écrit par
# harness/flux-os.py), les données personnelles fictives du royaume et le marqueur envoyé dans une
# charge refusée ($T/canaris). Les valeurs passent par un fichier de mode 600, jamais en argument ni à
# l'écran ; journaux et valeurs sont effacés après la recherche.
#
# Clés de Secret exclues, parce qu'elles nomment au lieu de prouver (convention des identifiants de
# clé d'AWS : seul le secret associé est secret) : `username`, `ACCESS_KEY_ID`, `REGION`, les clés
# de nommage des secrets que CNPG génère (`user`, `dbname`, `host`, `port`), et les
# parties publiques (`*.crt`, `*.pub`). Constat du 2026-12-13 : Garage journalise l'identifiant de
# clé, PostgreSQL et Flux les noms de rôle.
journaux_propres() {
  local d="$T/journaux" a="$T/aiguilles" n p primaire r=0
  rm -rf "$d"; mkdir -p "$d"; chmod 700 "$d"; ( umask 077; : > "$a" )
  while read -r n p; do
    kubectl -n "$n" logs "$p" --all-containers --prefix > "$d/$n.$p.log" 2>/dev/null || true
    kubectl -n "$n" logs "$p" --all-containers --prefix --previous > "$d/$n.$p.precedent.log" 2>/dev/null \
      || rm -f "$d/$n.$p.precedent.log"
  done < <(kubectl get pods -A --no-headers -o custom-columns=N:.metadata.namespace,P:.metadata.name)
  # Métriques : l'exportateur de CNPG (port 9187) est la seule source de la tranche (l'OS n'en
  # expose pas, architecture § 7), lu depuis le pod lui-même.
  primaire="$(kubectl -n donnees get pod -l cnpg.io/cluster=os-pg,cnpg.io/instanceRole=primary -o jsonpath='{.items[0].metadata.name}' 2>/dev/null)"
  [ -n "$primaire" ] && kubectl -n donnees exec "$primaire" -c postgres -- bash -c \
    'exec 3<>/dev/tcp/127.0.0.1/9187 && printf "GET /metrics HTTP/1.0\r\nHost: localhost\r\n\r\n" >&3 && cat <&3' \
    > "$d/metriques.os-pg.log" 2>/dev/null && grep -q '^cnpg_' "$d/metriques.os-pg.log" \
    || { rm -rf "$d" "$a"; echo "journaux: 🔴 métriques de os-pg illisibles"; return 1; }
  kubectl get secrets -A -o json | python3 -c '
import base64, json, sys
EXCLUES = {"username", "user", "dbname", "host", "port", "ACCESS_KEY_ID", "REGION"}
for s in json.load(sys.stdin)["items"]:
    if s.get("type") == "helm.sh/release.v1":
        continue  # l état chiffré de Helm : ses valeurs sont déjà cherchées dans leurs Secrets
    for k, v in (s.get("data") or {}).items():
        if k in EXCLUES or k.endswith((".crt", ".pub")):
            continue
        try:
            t = base64.b64decode(v).decode()
        except (ValueError, UnicodeDecodeError):
            continue
        for ligne in t.splitlines():
            ligne = ligne.strip()
            if ligne and not ligne.startswith("-----"):
                m = s["metadata"]
                print(m["namespace"] + "/" + m["name"] + ":" + k + "\t" + ligne)
' >> "$a" || { rm -rf "$d" "$a"; echo "journaux: 🔴 Secrets de la grappe illisibles"; return 1; }
  if [ -f "$T/jetons" ]; then cat "$T/jetons" >> "$a"; fi
  if [ -f "$T/canaris" ]; then cat "$T/canaris" >> "$a"; fi
  # Données personnelles fictives du royaume (`royaume-essai.yaml`) : nom et adresse de chaque personne.
  python3 - "$KZ_RACINE/deploiement/applicatif/briques/zone-2/royaume-essai.yaml" >> "$a" <<'PY' || r=1
import sys, yaml
for doc in yaml.safe_load_all(open(sys.argv[1])):
    for u in ((doc or {}).get("spec", {}).get("realm", {}).get("users") or []):
        for champ in ("email", "lastName"):
            if u.get(champ):
                print(f"royaume:{u['username']}:{champ}\t{u[champ]}")
PY
  KZ_AIGUILLES="$a" python3 "$KZ_RACINE/harness/journaux-propres.py" "$d" || r=1
  rm -rf "$d" "$a" "$T/jetons" "$T/canaris"
  return $r
}
