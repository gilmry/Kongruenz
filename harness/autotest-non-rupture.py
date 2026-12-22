#!/usr/bin/env python3
"""Gate `harnais`, partie courte : harness/contrat-non-rupture.py sait rougir (NFR-E05, story E0.2).

Sur des copies temporaires, le contrat jugé est la copie figée de 0.4.0 altérée d'un seul point :
  @negative chaque altération rougit la règle attendue du § 9.4, et elle seule (code 1) ;
  @edge     chaque ajout admis (chemin, schéma, propriété facultative, valeur d'énumération, branche
            de oneOf, texte) reste vert, avec une ligne « ✓ » par règle ;
  @security une copie figée retouchée se voit à son empreinte, même si le contrat suit la retouche.
"""
import copy, importlib.util, pathlib, shutil, subprocess, sys, tempfile, yaml

H = pathlib.Path(__file__).resolve().parent
SCRIPT = H / "contrat-non-rupture.py"
spec = importlib.util.spec_from_file_location("non_rupture", SCRIPT)
module = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(module)
REGLES = module.REGLES
FIGE = module.REFERENCE.read_bytes()
BASE = yaml.safe_load(FIGE)

S = lambda d: d["components"]["schemas"]
P = lambda d, nom: S(d)[nom]["properties"]
FAITS = lambda d: d["paths"]["/v1/faits"]["get"]


def poser(cible, cle, valeur):
    cible[cle] = valeur


def renommer(cible, ancien, nouveau):
    cible[nouveau] = cible.pop(ancien)


# (règle qui rougit, ce qui est altéré, altération)
RUPTURES = [
    ("chemin", "un chemin retiré", lambda d: d["paths"].pop("/v1/deploiements/{demande_id}")),
    ("chemin", "un chemin renommé", lambda d: renommer(d["paths"], "/sante", "/vie")),
    ("operation", "une opération retirée", lambda d: d["paths"]["/v1/faits"].pop("get")),
    ("operation", "un operationId changé", lambda d: poser(FAITS(d), "operationId", "lire")),
    ("operation", "une opération ouverte sans jeton", lambda d: poser(FAITS(d), "security", [])),
    ("operation", "le corps d'une requête changé", lambda d: poser(d["paths"]["/v1/commandes"]["post"]["requestBody"], "required", False)),
    ("parametre", "un paramètre retiré", lambda d: FAITS(d)["parameters"].pop()),
    ("parametre", "la borne d'un paramètre changée", lambda d: poser(FAITS(d)["parameters"][1]["schema"], "maximum", 100)),
    ("parametre", "un paramètre ajouté", lambda d: FAITS(d)["parameters"].append({"name": "tri", "in": "query", "required": True, "schema": {"type": "integer"}})),
    ("statut", "un code de statut retiré", lambda d: FAITS(d)["responses"].pop("401")),
    ("statut", "la réponse d'un statut changée", lambda d: poser(FAITS(d)["responses"]["200"]["content"]["application/json"]["schema"], "$ref", "#/components/schemas/Fait")),
    ("schema", "un schéma retiré", lambda d: S(d).pop("EtatDeploiement")),
    ("propriete", "une propriété retirée", lambda d: P(d, "PageFaits").pop("suivant")),
    ("propriete", "une propriété renommée", lambda d: renommer(P(d, "Commande"), "cause", "origine")),
    ("propriete", "une propriété retirée d'un objet imbriqué", lambda d: P(d, "PageFaits")["chaine"]["properties"].pop("resultat")),
    ("forme", "un type changé", lambda d: poser(P(d, "Accuse")["doublon"], "type", "string")),
    ("forme", "un format changé", lambda d: poser(P(d, "Fait")["survenu_le"], "format", "date")),
    ("forme", "un motif changé", lambda d: poser(S(d)["Revision"], "pattern", "^[0-9a-f]{7,40}$")),
    ("forme", "une constante changée", lambda d: poser(P(d, "ChargeConsentir")["consentement"], "const", "oui")),
    ("forme", "un minimum changé", lambda d: poser(P(d, "Commande")["version"], "minimum", 0)),
    ("forme", "un maxItems retiré", lambda d: P(d, "PageFaits")["faits"].pop("maxItems")),
    ("forme", "une borne posée", lambda d: poser(P(d, "Verification")["entrees"], "maximum", 10)),
    ("forme", "un renvoi de schéma changé", lambda d: poser(P(d, "ChargeSignaler")["objet"], "$ref", "#/components/schemas/Uuid")),
    ("requis", "un champ requis ajouté", lambda d: S(d)["Commande"]["required"].append("trace_id")),
    ("enumeration", "une valeur d'énumération retirée", lambda d: S(d)["TypeMessage"]["enum"].pop(0)),
    ("enumeration", "une valeur d'énumération renommée", lambda d: poser(P(d, "Refus")["code"]["enum"], 0, "jeton_manquant")),
    ("enumeration", "une énumération levée", lambda d: S(d)["Substrat"].pop("enum")),
    ("fermeture", "additionalProperties ouvert", lambda d: poser(S(d)["ChargeProposer"], "additionalProperties", True)),
    ("fermeture", "additionalProperties retiré", lambda d: P(d, "Verification")["rupture"].pop("additionalProperties")),
    ("branche", "une branche de oneOf retirée", lambda d: P(d, "Commande")["charge"]["oneOf"].pop()),
    ("branche", "une branche de oneOf changée", lambda d: poser(P(d, "Commande")["charge"]["oneOf"][0], "$ref", "#/components/schemas/Reference")),
    ("autre", "un champ qui n'est plus requis", lambda d: S(d)["Accuse"]["required"].remove("doublon")),
    ("autre", "le jeton par défaut levé", lambda d: poser(d, "security", [])),
    ("autre", "une méthode ajoutée à un chemin de 0.4.0", lambda d: poser(d["paths"]["/v1/faits"], "post", {"responses": {}})),
]
AJOUTS = [
    ("le contrat inchangé", lambda d: None),
    ("un chemin", lambda d: poser(d["paths"], "/v1/essais/{id}", copy.deepcopy(d["paths"]["/v1/faits"]))),
    ("un schéma", lambda d: poser(S(d), "Essai", {"type": "object", "additionalProperties": False, "required": ["x"]})),
    ("une propriété facultative", lambda d: poser(P(d, "Deploiement"), "essai", {"type": "integer"})),
    ("une valeur d'énumération", lambda d: P(d, "Refus")["code"]["enum"].insert(0, "essai")),
    ("une branche de oneOf", lambda d: P(d, "Commande")["charge"]["oneOf"].insert(0, {"$ref": "#/components/schemas/Reference"})),
    ("la version et les textes", lambda d: (d["info"].update(version="0.5.0", description="autre"), poser(S(d)["Revision"], "description", "autre"))),
]


def jouer(contrat, fige=FIGE):
    with tempfile.TemporaryDirectory() as t:
        t = pathlib.Path(t)
        (t / "harness").mkdir()
        (t / "docs/contrat/reference").mkdir(parents=True)
        shutil.copy(SCRIPT, t / "harness")
        (t / "docs/contrat/reference/openapi-0.4.0.yaml").write_bytes(fige)
        if contrat is not None:
            (t / "docs/contrat/openapi.yaml").write_text(yaml.safe_dump(contrat, allow_unicode=True), encoding="utf-8")
        r = subprocess.run([sys.executable, str(t / "harness" / SCRIPT.name)], capture_output=True, text=True, timeout=60)
    marque = lambda s: [l[4:] for l in r.stdout.splitlines() if l.startswith(f"  {s} ")]
    return r.returncode, marque("✓"), marque("✗")


def altere(alteration):
    d = copy.deepcopy(BASE)
    alteration(d)
    return d


echec = 0


def dire(bon, texte, detail=""):
    global echec
    echec |= not bon
    print(f"  {'✓' if bon else '✗'} non-rupture : {texte}{'' if bon else f' : {detail}'}")


for regle, nom, alteration in RUPTURES:
    code, verts, rouges = jouer(altere(alteration))
    dire(code == 1 and rouges == [REGLES[regle]] and len(verts) == len(REGLES) - 1,
         f"{nom} → rouge « {REGLES[regle]} »", f"code {code}, rouges {rouges}")
for nom, alteration in AJOUTS:
    code, verts, rouges = jouer(altere(alteration))
    dire(code == 0 and verts == list(REGLES.values()), f"{nom}, admis → vert", f"code {code}, rouges {rouges}")

retouche = altere(lambda d: S(d)["Substrat"]["enum"].pop())
code, _, rouges = jouer(retouche, yaml.safe_dump(retouche, allow_unicode=True).encode())
dire(code == 1 and rouges == [REGLES["reference"]], "copie figée retouchée → rouge à l'empreinte", f"code {code}, rouges {rouges}")
code, _, rouges = jouer(None)
dire(code == 1 and len(rouges) == 1, "contrat absent → rouge", f"code {code}, rouges {rouges}")
sans = sorted(set(REGLES) - {"reference"} - {r for r, _, _ in RUPTURES})
dire(not sans, "chaque règle a son altération", f"sans altération : {sans}")
sys.exit(echec)
