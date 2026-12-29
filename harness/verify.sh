#!/usr/bin/env bash
# Gate `verify` : contrôles structurels, sans compiler (exit 0 = 🟢, ≠0 = 🔴).
#   V1 formatage (cargo fmt --check) des crates jugés ;
#   V2 pureté des domaines : un crate *-domain ne dépend directement que de kongruenz-kernel,
#      thiserror et serde (CLAUDE.md) ; écarts hérités en cliquet dans harness/ecarts-purete.txt
#      (un écart listé qui a disparu rougit aussi : retirer la ligne) ; entite-domain est plus
#      strict : kongruenz-kernel et thiserror seulement, sans serde (architecture de l'OS d'entité
#      § 0 et § 1, ADR-022 ; TE-E01) ;
#   V3 le noyau ne dépend d'aucun adaptateur (sqlx, actix-web, reqwest, tokio-postgres) ;
#   V4 SECURITY.md, AGENTS.md et Cargo.lock sont versionnés ;
#   V5 le binaire de la tranche (kongruenz-monolith) ne lie, parmi les crates du workspace, que le
#      noyau, ses bus, le contrat, les crates nommés de l'associé (domaine, cas d'usage, adaptateur
#      HTTP, journal PostgreSQL), les crates nommés du déploiement consenti (domaine, cas d'usage,
#      entrée par la route des commandes) et les adaptateurs du noyau (PostgreSQL, OpenBao,
#      Keycloak, mémoire), et les crates nommés de l'OS d'entité (entite-domain, entite-application,
#      entite-http) (story 0.3 : aucun autre module monté ; story 2.3 : l'adaptateur HTTP ;
#      story 4.5b : les adaptateurs réels, attente-4.5 E-1 et E-8 ; story L.3 : le déploiement,
#      décision du PO du 2026-12-14, ADR-019 ; story E0.1 : l'OS d'entité, ADR-022, A-3) ;
#   V6 périmètre : aucun lien versionné ne sort du dépôt (Foyer et Sluis se lisent, ils ne
#      s'écrivent pas depuis ici ; story 3.2, I-6) ;
#   V7 aucun crate d'un OS (associe-*, deploiement-*, entite-*, et tout <os>-domain, -application,
#      -http ou -postgres à venir) n'atteint un crate d'un autre OS, même à travers un crate
#      commun ; seul le binaire les connaît tous (architecture de l'OS d'entité § 0 ; TE-E01).
#      Dépendances de développement exclues : les tests de deploiement-http passent par la route
#      d'associe-http. Écart hérité : harness/ecarts-purete.txt, comme V2.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
cd "$KZ_RACINE"
rouge() { echo "verify: 🔴 $*"; exit 1; }

# shellcheck disable=SC2046
cargo fmt --check $(paquets_juges) >/dev/null 2>&1 || rouge "V1 formatage : lancer cargo fmt (crates jugés)."

ECARTS="$KZ_RACINE/harness/ecarts-purete.txt"
cargo metadata --format-version 1 --no-deps | python3 -c '
import json, re, sys
permis = {"kongruenz-kernel", "thiserror", "serde"}
# entite-domain ne prend pas serde : architecture de l OS d entité § 0 et § 1 (TE-E01).
permis_de = {"entite-domain": permis - {"serde"}}
adaptateurs = {"sqlx", "actix-web", "reqwest", "tokio-postgres", "sea-orm"}
declares = set()
try:
    for l in open(sys.argv[1], encoding="utf-8"):
        l = l.split("#")[0].strip()
        if l:
            c, d = l.split()[:2]
            declares.add((c, d))
except FileNotFoundError:
    pass
vus, rouge = set(), []
paquets = json.load(sys.stdin)["packages"]
locaux = {p["name"]: {d["name"] for d in p["dependencies"] if d["kind"] is None and d.get("path")} for p in paquets}
if "kongruenz-monolith" in locaux:
    lies, pile = set(), list(locaux["kongruenz-monolith"])
    while pile:
        n = pile.pop()
        if n not in lies:
            lies.add(n)
            pile.extend(locaux.get(n, ()))
    tranche = {"kongruenz-kernel", "kongruenz-event-bus-inmemory", "kongruenz-contrat",
               "associe-domain", "associe-application", "associe-http",
               # Story 4.5b (attente-4.5 E-1) : adaptateurs du noyau et journal de l associe ;
               # kongruenz-memoire pour les habilitations et révocations en mémoire (ADR-012).
               "associe-postgres", "kongruenz-postgres", "kongruenz-openbao",
               "kongruenz-keycloak", "kongruenz-memoire",
               # Story L.3 (décision du PO du 2026-12-14, ADR-019) : le déploiement consenti, ses
               # trois crates nommés et rien d autre.
               "deploiement-domain", "deploiement-application", "deploiement-http",
               # Story E0.1 (ADR-022, A-3, décision du PO du 2026-12-20) : l OS d entité, ses trois
               # crates nommés et rien d autre (pas de entite-postgres).
               "entite-domain", "entite-application", "entite-http"}
    for n in sorted(lies):
        if n not in tranche:
            rouge.append(f"V5 le binaire de la tranche lie {n} (seuls noyau, bus, contrat, associe-domain, -application, -http, -postgres, deploiement-domain, -application, -http, entite-domain, entite-application, entite-http, adaptateurs du noyau)")
for p in paquets:
    deps = {d["name"] for d in p["dependencies"] if d["kind"] is None}
    if p["name"].endswith("-domain"):
        for d in sorted(deps - permis_de.get(p["name"], permis)):
            vus.add((p["name"], d))
    if p["name"] == "kongruenz-kernel":
        for d in sorted(deps & adaptateurs):
            rouge.append(f"V3 le noyau dépend de l adaptateur {d}")
# V7 : un OS est un préfixe <os>- porté par au moins un crate <os>-domain, -application, -http ou
# -postgres ; kongruenz- est le commun, pas un OS. Un crate se nomme, il ne se range pas par dossier.
couche = re.compile(r"^(.+)-(domain|application|http|postgres)$")
systemes = {m[1] for m in map(couche.match, locaux) if m} - {"kongruenz"}
liens = {p["name"]: {d["name"] for d in p["dependencies"] if d["kind"] != "dev"} for p in paquets}
def os_de(n):
    return next((s for s in systemes if n.startswith(s + "-")), None)
croises = set()
for c in liens:
    if os_de(c) is None:
        continue
    atteints, pile = set(), list(liens[c])
    while pile:
        n = pile.pop()
        if n not in atteints:
            atteints.add(n)
            pile += liens.get(n, ())
    croises |= {(c, n) for n in atteints if os_de(n) not in (None, os_de(c))}
for c, d in sorted(croises - declares):
    rouge.append(f"V7 {c} atteint {d} (un OS ne dépend pas d un autre OS ; seul le binaire les connaît tous)")
for c, d in sorted(vus - declares):
    rouge.append(f"V2 {c} dépend de {d} (domaine pur : " + ", ".join(sorted(permis_de.get(c, permis))) + ")")
for c, d in sorted(declares - vus - croises):
    rouge.append(f"V2 écart déclaré disparu : {c} {d} (retirer la ligne de harness/ecarts-purete.txt)")
for r in rouge:
    print("  ✗", r)
sys.exit(1 if rouge else 0)
' "$ECARTS" || rouge "V2/V3/V5/V7 sens des dépendances."

for f in SECURITY.md AGENTS.md Cargo.lock; do
  [ -f "$f" ] || rouge "V4 $f absent."
  if git -C "$KZ_RACINE" rev-parse --git-dir >/dev/null 2>&1; then
    git -C "$KZ_RACINE" ls-files --error-unmatch "$f" >/dev/null 2>&1 || rouge "V4 $f non versionné."
  fi
done
if git -C "$KZ_RACINE" rev-parse --git-dir >/dev/null 2>&1; then
  racine="$(cd "$KZ_RACINE" && pwd -P)"
  while IFS= read -r -d '' f; do
    if [ -L "$f" ]; then
      cible="$(cd "$(dirname "$f")" && realpath -m "$(readlink "$f")")"
      case "$cible/" in "$racine"/*) ;; *) rouge "V6 périmètre : le lien $f sort du dépôt ($cible).";; esac
    fi
  done < <(git -C "$KZ_RACINE" ls-files -z --full-name | sed -z "s|^|$KZ_RACINE/|")
fi
echo "verify: 🟢 formatage, pureté des domaines, OS isolés, noyau sans adaptateur, tranche bornée, périmètre, fichiers de sécurité."
