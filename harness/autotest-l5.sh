#!/usr/bin/env bash
# Autotest des constats de la story L.5 (harness/l5-constat.py, gate `l5`) : sur des objets Flux
# fictifs de la forme lue en grappe le 2026-12-15, chaque constat est vert sur le cas juste, puis
# rouge pour CHAQUE attente cassée une à une (étiquette, empreinte, origine, Ready, pile, retour à
# « dev », artefact remplacé…). Sans grappe ; joué par harness/autotest.sh.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
F="$(mktemp -d)"; trap 'rm -rf "$F"' EXIT
python3 - "$F" "$KZ_RACINE/harness/l5-constat.py" <<'PY'
import copy, json, os, subprocess, sys
F, CONSTAT = sys.argv[1], sys.argv[2]
C = "0123456789abcdef0123456789abcdef01234567"
R = "fedcba9876543210fedcba9876543210fedcba98"
E = "sha256:" + "ab" * 32
E0 = "sha256:" + "cd" * 32
V = "0.1.0-g" + C[:12]
source = {"spec": {"ref": {"tag": C, "digest": E}},
          "status": {"artifact": {"revision": f"{C}@{E}", "metadata": {
              "org.opencontainers.image.revision": f"story/L5@sha1:{C}"}}}}
ks = {"status": {"conditions": [{"type": "Ready", "status": "True"}],
                 "lastAppliedRevision": f"{C}@{E}", "lastAppliedOriginRevision": f"story/L5@sha1:{C}"}}
hr = {"status": {"conditions": [{"type": "Ready", "status": "True"}],
                 "history": [{"chartName": "pile-carnet", "chartVersion": V}]}}
src_avant = {"spec": {"ref": {"tag": C, "digest": E0}}, "status": {"artifact": {"revision": f"dev@{E0}"}}}
ks_avant = {"status": {"lastAppliedRevision": f"dev@{E0}", "lastAppliedOriginRevision": f"main@sha1:{C}"}}
src_rouge = {"spec": {"ref": {"tag": R}}, "status": {"artifact": {"revision": f"dev@{E0}"}}}

def ecrire(nom, objet):
    p = os.path.join(F, nom)
    json.dump(objet, open(p, "w"))
    return p

def jouer(args):
    r = subprocess.run([sys.executable, CONSTAT, *args], capture_output=True, text=True)
    return r.returncode

echecs = 0
def cas(libelle, args, attendu):
    global echecs
    c = jouer(args)
    bon = (c == 0) == attendu
    print(f"  {'✓' if bon else '✗'} {libelle} : {'vert' if c == 0 else 'rouge'}")
    echecs += 0 if bon else 1

def muter(base, chemin, valeur):
    o = copy.deepcopy(base)
    x = o
    for k in chemin[:-1]:
        x = x[k]
    if valeur is None:
        x.pop(chemin[-1], None)
    else:
        x[chemin[-1]] = valeur
    return o

def applique(s=source, k=ks, h=hr, commit=C, version=V):
    return ["applique", ecrire("s.json", s), ecrire("k.json", k), ecrire("h.json", h), commit, version]

cas("appliqué, cas juste", applique(), True)
cas("source restée sur « dev »", applique(s=muter(source, ["spec", "ref", "tag"], "dev")), False)
cas("source non épinglée", applique(s=muter(source, ["spec", "ref", "digest"], None)), False)
cas("artefact servi ≠ empreinte épinglée", applique(s=muter(source, ["status", "artifact", "revision"], f"{C}@{E0}")), False)
cas("origine de l'artefact = autre commit", applique(s=muter(source, ["status", "artifact", "metadata", "org.opencontainers.image.revision"], f"main@sha1:{R}")), False)
cas("Kustomization non prête", applique(k=muter(ks, ["status", "conditions"], [{"type": "Ready", "status": "False"}])), False)
cas("Kustomization sur une autre empreinte", applique(k=muter(ks, ["status", "lastAppliedRevision"], f"dev@{E0}")), False)
cas("Kustomization sur une autre origine", applique(k=muter(ks, ["status", "lastAppliedOriginRevision"], f"main@sha1:{R}")), False)
cas("HelmRelease non prête", applique(h=muter(hr, ["status", "conditions"], [{"type": "Ready", "status": "False"}])), False)
cas("HelmRelease sur la pile ancienne 0.1.0 (E-12)", applique(h=muter(hr, ["status", "history"], [{"chartName": "pile-carnet", "chartVersion": "0.1.0"}])), False)

def rouge(sa=src_avant, sp=src_rouge, ka=ks_avant, kp=ks_avant, commit=R):
    return ["rouge", ecrire("sa.json", sa), ecrire("sp.json", sp), ecrire("ka.json", ka), ecrire("kp.json", kp), commit]

cas("revision_introuvable, cas juste", rouge(), True)
cas("source revenue à « dev »", rouge(sp=muter(src_rouge, ["spec", "ref", "tag"], "dev")), False)
cas("source encore épinglée", rouge(sp=muter(src_rouge, ["spec", "ref", "digest"], E)), False)
cas("artefact de la source remplacé", rouge(sp=muter(src_rouge, ["status", "artifact", "revision"], f"{R}@{E}")), False)
cas("dernier artefact appliqué remplacé", rouge(kp=muter(ks_avant, ["status", "lastAppliedRevision"], f"{R}@{E}")), False)
cas("origine appliquée remplacée", rouge(kp=muter(ks_avant, ["status", "lastAppliedOriginRevision"], f"main@sha1:{R}")), False)

cas("publication sans déploiement, cas juste", ["inchange", ecrire("a.json", ks_avant), ecrire("b.json", ks_avant)], True)
cas("publication qui a déployé", ["inchange", ecrire("a.json", ks_avant), ecrire("b.json", ks)], False)
sys.exit(1 if echecs else 0)
PY
