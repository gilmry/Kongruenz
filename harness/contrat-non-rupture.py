#!/usr/bin/env python3
"""Non-rupture du contrat contre 0.4.0 (NFR-E05 ; docs/conception/os-entite/03-architecture.md § 9.4).

Compare docs/contrat/openapi.yaml à la copie figée docs/contrat/reference/openapi-0.4.0.yaml, dont
l'empreinte SHA-256 est celle du fichier au tag `tranche-1`. Joué par harness/run-contrat.sh après
harness/contrat-schemas.py (anti-dérive des schémas) : aucun des deux ne fait le travail de l'autre.

Refus par défaut : tout nœud de 0.4.0 se retrouve identique, hors textes (`info`, `description`,
`summary`, `title`, exemples). Seuls ajouts admis : chemins, schémas, propriétés facultatives,
valeurs d'énumération, branches de `oneOf`. Un écart que nulle règle du § 9.4 ne nomme rougit sous la
dernière règle. Une ligne « ✓ » ou « ✗ » par règle ; code 1 si l'une rougit.
Se teste par harness/autotest-non-rupture.py.
"""
import hashlib, json, pathlib, sys, yaml

RACINE = pathlib.Path(__file__).resolve().parent.parent
OPENAPI = RACINE / "docs/contrat/openapi.yaml"
REFERENCE = RACINE / "docs/contrat/reference/openapi-0.4.0.yaml"
# git show tranche-1:docs/contrat/openapi.yaml | sha256sum
EMPREINTE = "a44e6c70e5ca4e5bedc924ef52d2512a5e1c67d6350fbc50faf4e5b1d79757d1"

REGLES = {
    "reference": "copie figée de 0.4.0 à l'empreinte du tag tranche-1",
    "chemin": "aucun chemin retiré",
    "operation": "aucune opération retirée ou changée",
    "parametre": "aucun paramètre retiré ou changé",
    "statut": "aucun code de statut retiré ou changé",
    "schema": "aucun schéma retiré",
    "propriete": "aucune propriété retirée ou renommée",
    "forme": "aucun type, format, motif, constante ou borne changé",
    "requis": "aucun champ requis ajouté à un schéma de 0.4.0",
    "enumeration": "aucune valeur d'énumération retirée ou renommée",
    "fermeture": "aucun additionalProperties changé",
    "branche": "aucune branche de oneOf retirée ou changée",
    "autre": "aucun autre écart que les ajouts admis",
}
TEXTES = {"description", "summary", "title", "example", "examples"}
METHODES = {"get", "put", "post", "delete", "options", "head", "patch", "trace"}
FORME = {"$ref", "type", "format", "pattern", "const", "default", "minimum", "maximum",
         "exclusiveMinimum", "exclusiveMaximum", "multipleOf", "minLength", "maxLength",
         "minItems", "maxItems", "uniqueItems", "minProperties", "maxProperties"}
ABSENT = object()


def nu(n, noms=False):
    """Le nœud sans ses textes ; sous `properties`, les clés sont des noms, jamais des textes."""
    if isinstance(n, dict):
        return {k: nu(v, k == "properties" and not noms) for k, v in n.items() if noms or k not in TEXTES}
    return [nu(v) for v in n] if isinstance(n, list) else n


def egal(a, b):
    """Égalité stricte (true n'est pas 1), sans les textes ; un nœud absent n'égale rien."""
    if a is ABSENT or b is ABSENT:
        return a is b
    return json.dumps(nu(a), sort_keys=True) == json.dumps(nu(b), sort_keys=True)


class Comparaison:
    def __init__(self):
        self.ecarts = {r: [] for r in REGLES}

    def ecart(self, regle, ou, quoi):
        self.ecarts[regle].append(f"{ou} : {quoi}")

    def cles(self, ref, act, regle, ou, sauf=()):
        """Chaque clé, d'un côté ou de l'autre, porte la même valeur."""
        for k in sorted((set(ref) | set(act)) - TEXTES - set(sauf)):
            if not egal(ref.get(k, ABSENT), act.get(k, ABSENT)):
                self.ecart(regle, ou, f"{k} changé")

    def schema(self, ref, act, ou):
        if not isinstance(ref, dict) or not isinstance(act, dict):
            if not egal(ref, act):
                self.ecart("forme", ou, "schéma changé")
            return
        for k in sorted((set(ref) | set(act)) - TEXTES):
            r, a = ref.get(k, ABSENT), act.get(k, ABSENT)
            if k == "properties":
                r, a = ({} if x is ABSENT else x for x in (r, a))
                for nom, s in r.items():
                    if nom not in a:
                        self.ecart("propriete", ou, f"{nom} retirée")
                    else:
                        self.schema(s, a[nom], f"{ou}.{nom}")
            elif k == "required":
                r, a = (set() if x is ABSENT else set(x) for x in (r, a))
                for nom in sorted(a - r):
                    self.ecart("requis", ou, f"{nom} devient requis")
                for nom in sorted(r - a):
                    self.ecart("autre", ou, f"{nom} n'est plus requis")
            elif k == "enum":
                if r is ABSENT:
                    self.ecart("forme", ou, "énumération posée sur un champ qui n'en avait pas")
                    continue
                for v in r:
                    if a is ABSENT or not any(egal(v, w) for w in a):
                        self.ecart("enumeration", ou, f"{v} retirée")
            elif k == "additionalProperties":
                if not egal(r, a):
                    self.ecart("fermeture", ou, "additionalProperties changé")
            elif k == "oneOf" and r is not ABSENT:
                for b in r:
                    if a is ABSENT or not any(egal(b, c) for c in a):
                        self.ecart("branche", ou, f"{json.dumps(nu(b), ensure_ascii=False)} retirée ou changée")
            elif k == "items" and r is not ABSENT and a is not ABSENT:
                self.schema(r, a, f"{ou}[]")
            elif not egal(r, a):
                self.ecart("forme" if k in FORME or k == "items" else "autre", ou, f"{k} changé")

    def chemins(self, ref, act):
        for chemin, r in ref.items():
            if chemin not in act:
                self.ecart("chemin", chemin, "retiré")
                continue
            a = act[chemin]
            self.cles(r, a, "autre", chemin, METHODES & set(r))
            for m in sorted(METHODES & set(r)):
                if m in a:
                    self.operation(r[m], a[m], f"{m} {chemin}")
                else:
                    self.ecart("operation", chemin, f"{m} retirée")

    def operation(self, ref, act, ou):
        self.cles(ref, act, "operation", ou, {"parameters", "responses"})
        r, a = ({(p.get("in"), p.get("name")): p for p in o.get("parameters", [])} for o in (ref, act))
        for c in sorted(set(r) | set(a), key=str):
            if not egal(r.get(c, ABSENT), a.get(c, ABSENT)):
                self.ecart("parametre", ou, f"{c[1]} retiré, ajouté ou changé")
        self.cles(ref.get("responses", {}), act.get("responses", {}), "statut", ou)

    def document(self, ref, act):
        self.chemins(ref["paths"], act.get("paths") or {})
        rc, ac = ref["components"], act.get("components") or {}
        for nom, s in rc["schemas"].items():
            if nom not in (ac.get("schemas") or {}):
                self.ecart("schema", nom, "retiré")
            else:
                self.schema(s, ac["schemas"][nom], nom)
        self.cles(rc, ac, "autre", "components", {"schemas"})
        self.cles(ref, act, "autre", "racine", {"info", "paths", "components"})


def main():
    try:
        octets = REFERENCE.read_bytes()
        ref = yaml.safe_load(octets)
        act = yaml.safe_load(OPENAPI.read_text(encoding="utf-8"))
        c = Comparaison()
        if hashlib.sha256(octets).hexdigest() != EMPREINTE:
            c.ecart("reference", REFERENCE.name, "l'empreinte n'est pas celle du tag tranche-1")
        c.document(ref, act)
    except (OSError, yaml.YAMLError, AttributeError, KeyError, TypeError) as e:
        print(f"  ✗ contrat illisible : {type(e).__name__} {e}")
        return 1
    for regle, titre in REGLES.items():
        ecarts = c.ecarts[regle]
        print(f"  {'✗' if ecarts else '✓'} {titre}")
        for e in ecarts:
            print(f"      {e}")
    return 1 if any(c.ecarts.values()) else 0


if __name__ == "__main__":
    sys.exit(main())
