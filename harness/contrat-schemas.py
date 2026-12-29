#!/usr/bin/env python3
"""Schémas fermés du contrat, un fichier par type de message (ADR-013).

docs/contrat/openapi.yaml est la source écrite ; docs/contrat/schemas/<Type>.<version>.json en est
la forme autonome (draft 2020-12, références internes en $defs), lue par les tests Rust.
  --ecrire    (re)écrit les fichiers depuis openapi.yaml ;
  sans option vérifie que les fichiers sont égaux à ce que donnerait openapi.yaml (anti-dérive) :
              code 1 et la liste des écarts sinon.
"""
import json, sys, pathlib, yaml

RACINE = pathlib.Path(__file__).resolve().parent.parent
OPENAPI = RACINE / "docs/contrat/openapi.yaml"
DOSSIER = RACINE / "docs/contrat/schemas"
# Types de message qui passent la frontière ; leurs dépendances vont en $defs.
RACINES = ["Commande", "Accuse", "Fait", "PageFaits", "Verification", "Refus", "Deploiement",
           "Entite", "DecisionOrgane"]


def construire():
    spec = yaml.safe_load(OPENAPI.read_text(encoding="utf-8"))
    version = "1"  # version des schémas de message (la première) ; une rupture en ouvre une autre
    comps = spec["components"]["schemas"]

    def refs(noeud, vus):
        if isinstance(noeud, dict):
            r = noeud.get("$ref")
            if r:
                nom = r.rsplit("/", 1)[1]
                if nom not in vus:
                    vus.add(nom)
                    refs(comps[nom], vus)
            for v in noeud.values():
                refs(v, vus)
        elif isinstance(noeud, list):
            for v in noeud:
                refs(v, vus)
        return vus

    def reecrire(noeud):
        if isinstance(noeud, dict):
            return {k: ("#/$defs/" + v.rsplit("/", 1)[1] if k == "$ref" else reecrire(v))
                    for k, v in noeud.items()}
        if isinstance(noeud, list):
            return [reecrire(v) for v in noeud]
        return noeud

    sortie = {}
    for nom in RACINES:
        schema = {"$schema": "https://json-schema.org/draft/2020-12/schema",
                  "$id": f"https://kongruenz.example/contrat/{nom}.{version}.json"}
        schema.update(reecrire(comps[nom]))
        deps = sorted(refs(comps[nom], set()))
        if deps:
            schema["$defs"] = {d: reecrire(comps[d]) for d in deps}
        sortie[f"{nom}.{version}.json"] = json.dumps(schema, ensure_ascii=False, indent=2) + "\n"
    return sortie


def main():
    attendus = construire()
    if "--ecrire" in sys.argv:
        DOSSIER.mkdir(parents=True, exist_ok=True)
        for f in DOSSIER.glob("*.json"):
            if f.name not in attendus:
                f.unlink()
        for nom, texte in attendus.items():
            (DOSSIER / nom).write_text(texte, encoding="utf-8")
        print(f"contrat : {len(attendus)} schémas écrits dans {DOSSIER.relative_to(RACINE)}")
        return 0
    ecarts = []
    presents = {f.name for f in DOSSIER.glob("*.json")} if DOSSIER.exists() else set()
    for nom, texte in attendus.items():
        f = DOSSIER / nom
        if not f.exists():
            ecarts.append(f"{nom} absent")
        elif f.read_text(encoding="utf-8") != texte:
            ecarts.append(f"{nom} diffère de openapi.yaml")
    ecarts += [f"{n} n'a pas de type dans openapi.yaml" for n in sorted(presents - set(attendus))]
    for e in ecarts:
        print("  ✗", e)
    return 1 if ecarts else 0


if __name__ == "__main__":
    sys.exit(main())
