#!/usr/bin/env python3
"""Constats de la story L.5 (gate `l5`, harness/run-l5.sh) sur les objets Flux lus dans la grappe.

Chaque constat lit des fichiers JSON (`kubectl get … -o json`) et imprime une ligne par attente :
« ✓ » si elle tient, « ✗ » sinon ; sortie 0 si toutes tiennent, 1 sinon. Aucun Secret n'est lu ici.
L'autotest (harness/autotest-l5.sh) prouve que chaque attente sait rougir.

Usage :
  l5-constat.py applique <source.json> <kustomization.json> <helmrelease.json> <commit> <version de pile>
      la source vise l'étiquette du commit autorisé et l'épingle par l'empreinte de son artefact,
      dont l'origine est ce commit ; la Kustomization est prête et a appliqué cette empreinte et
      cette origine ; la HelmRelease est prête sur la pile de ce commit (E-12).
  l5-constat.py rouge <source avant> <source après> <ks avant> <ks après> <commit sans étiquette>
      `revision_introuvable` : la source vise l'étiquette du commit, sans empreinte, et ne revient
      pas à « dev » ; son artefact et le dernier artefact appliqué sont inchangés.
  l5-constat.py inchange <ks avant> <ks après>
      une publication sans déploiement n'a rien appliqué.
"""
import json
import re
import sys

EMPREINTE = re.compile(r"^sha256:[0-9a-f]{64}$")
ok = True


def attendre(cond, libelle):
    global ok
    print(f"  {'✓' if cond else '✗'} {libelle}")
    ok = ok and bool(cond)


def lire(chemin):
    with open(chemin, encoding="utf-8") as f:
        return json.load(f)


def empreinte(revision):
    """`<étiquette>@sha256:<hex>` ou `sha256:<hex>` → `sha256:<hex>` ; sinon None."""
    e = (revision or "").split("@", 1)[-1]
    return e if EMPREINTE.match(e) else None


def est_le_commit(origine, commit):
    return bool(origine) and (origine == commit or origine.endswith(f"@sha1:{commit}") or origine == f"sha1:{commit}")


def condition(objet, type_):
    for c in (objet.get("status") or {}).get("conditions") or []:
        if c.get("type") == type_:
            return c.get("status")
    return None


def applique(source, ks, hr, commit, version):
    ref = (source.get("spec") or {}).get("ref") or {}
    art = (source.get("status") or {}).get("artifact") or {}
    st = ks.get("status") or {}
    attendre(ref.get("tag") == commit, f"source : étiquette visée = le commit autorisé ({ref.get('tag')})")
    attendre(EMPREINTE.match(ref.get("digest") or "") is not None, f"source : épinglée par empreinte ({ref.get('digest')})")
    attendre(empreinte(art.get("revision")) == ref.get("digest"), f"source : artefact servi = l'empreinte épinglée ({art.get('revision')})")
    attendre(est_le_commit((art.get("metadata") or {}).get("org.opencontainers.image.revision"), commit),
             "source : origine de l'artefact (org.opencontainers.image.revision) = le commit")
    attendre(condition(ks, "Ready") == "True", "Kustomization prête (Ready)")
    attendre(empreinte(st.get("lastAppliedRevision")) == ref.get("digest"),
             f"Kustomization : empreinte appliquée = l'empreinte épinglée ({st.get('lastAppliedRevision')})")
    attendre(est_le_commit(st.get("lastAppliedOriginRevision"), commit),
             f"Kustomization : origine appliquée = le commit ({st.get('lastAppliedOriginRevision')})")
    hist = ((hr.get("status") or {}).get("history") or [{}])[0]
    attendre(condition(hr, "Ready") == "True", "HelmRelease prête (Ready)")
    attendre(hist.get("chartVersion") == version,
             f"HelmRelease : pile de ce commit ({hist.get('chartName')} {hist.get('chartVersion')}, attendu {version})")


def rouge(src_avant, src_apres, ks_avant, ks_apres, commit):
    ref = (src_apres.get("spec") or {}).get("ref") or {}
    a0 = ((src_avant.get("status") or {}).get("artifact") or {}).get("revision")
    a1 = ((src_apres.get("status") or {}).get("artifact") or {}).get("revision")
    s0, s1 = ks_avant.get("status") or {}, ks_apres.get("status") or {}
    attendre(ref.get("tag") == commit, f"source : étiquette visée = le commit sans étiquette ({ref.get('tag')}), pas « dev »")
    attendre(not ref.get("digest"), "source : aucune empreinte épinglée")
    attendre(a0 is not None and a1 == a0, f"source : artefact gardé ({a1})")
    attendre(s0.get("lastAppliedRevision") is not None and s1.get("lastAppliedRevision") == s0.get("lastAppliedRevision"),
             f"Kustomization : dernier artefact appliqué gardé ({s1.get('lastAppliedRevision')})")
    attendre(s1.get("lastAppliedOriginRevision") == s0.get("lastAppliedOriginRevision"),
             f"Kustomization : origine appliquée gardée ({s1.get('lastAppliedOriginRevision')})")


def inchange(ks_avant, ks_apres):
    s0, s1 = ks_avant.get("status") or {}, ks_apres.get("status") or {}
    attendre(s0.get("lastAppliedRevision") is not None and s1.get("lastAppliedRevision") == s0.get("lastAppliedRevision")
             and s1.get("lastAppliedOriginRevision") == s0.get("lastAppliedOriginRevision"),
             f"publication sans déploiement : rien d'appliqué ({s1.get('lastAppliedOriginRevision')})")


def main(argv):
    if argv[:1] == ["applique"] and len(argv) == 6:
        applique(lire(argv[1]), lire(argv[2]), lire(argv[3]), argv[4], argv[5])
    elif argv[:1] == ["rouge"] and len(argv) == 6:
        rouge(lire(argv[1]), lire(argv[2]), lire(argv[3]), lire(argv[4]), argv[5])
    elif argv[:1] == ["inchange"] and len(argv) == 3:
        inchange(lire(argv[1]), lire(argv[2]))
    else:
        print(__doc__)
        return 2
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
