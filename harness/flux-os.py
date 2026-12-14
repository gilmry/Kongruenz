#!/usr/bin/env python3
"""Flux critiques rejoués contre l'OS d'associé LIVRÉ (story 4.5b, attente-4.5 E-1), par HTTP seul.

Usage : flux-os.py <étape> ; environnement :
  KZ_OS        adresse de l'OS (http://127.0.0.1:31081)
  KZ_KC        adresse de Keycloak vue du poste (http://127.0.0.1:31080)
  KZ_ROYAUME   royaume (kongruenz-tranche)
  KZ_MDP_1, KZ_MDP_2, KZ_SECRET_AGENT : valeurs fictives tirées à la levée, lues dans la grappe par
               l'appelant ; jamais affichées, jamais écrites.
  KZ_JETONS    (facultatif) fichier où chaque jeton émis par Keycloak est ajouté, pour que la story
               4.7 (harness/journaux-propres.sh) le cherche dans les journaux ; effacé par elle.
  KZ_CANARI    (facultatif) marqueur fictif envoyé dans une charge hors forme, qui doit être refusée
               sans écho et n'apparaître dans aucun journal (DoD 8).
Étapes :
  flux        flux 1 (proposer, consentir, chaîne intacte, fait « consentie »), flux 2 (signaler,
              pas d'escalade sans décision humaine, agent refusé, décision, « conflit_escalade »),
              flux 4 (sans jeton, jeton forgé, jeton d'agent), flux 5 (doublon, une seule entrée),
              révocation par la déconnexion Keycloak (A-14) ; imprime sur la sortie l'identifiant
              d'une proposition fraîche de deux entrées, pour le flux 3.
  verifier <proposition> <attendu>   vérification du flux `associe.rfc` : « intacte » ou « rompue ».
  signataire-absent                  une commande doit être refusée 503 `signataire_indisponible`.
  ecrire      story 4.6 : une proposition consentie (deux entrées), sa chaîne intacte ; imprime
              « PROPOSITION <id> ».
  relire <proposition>               story 4.6 : chaîne intacte, deux entrées (après restauration).
  absente <proposition>              story 4.6 : aucune entrée (écrite après l'instant restauré).
  refus       flux 4 seul (autotest : harness/autotest-livraison.sh).
Sortie 0 si tout tient ; sinon 1 et la première attente déçue (jamais un jeton ni une valeur).
"""
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid

OS = os.environ.get("KZ_OS", "http://127.0.0.1:31081")
KC = os.environ.get("KZ_KC", "http://127.0.0.1:31080")
ROYAUME = os.environ.get("KZ_ROYAUME", "kongruenz-tranche")


class Decu(Exception):
    pass


def attendre(cond, libelle):
    if not cond:
        raise Decu(libelle)
    print(f"  ✓ {libelle}")


def http(methode, url, corps=None, jeton=None, forme="json"):
    entetes = {}
    donnees = None
    if corps is not None:
        if forme == "json":
            donnees = json.dumps(corps).encode()
            entetes["Content-Type"] = "application/json"
        else:
            donnees = urllib.parse.urlencode(corps).encode()
            entetes["Content-Type"] = "application/x-www-form-urlencoded"
    if jeton:
        entetes["Authorization"] = f"Bearer {jeton}"
    r = urllib.request.Request(url, data=donnees, headers=entetes, method=methode)
    try:
        with urllib.request.urlopen(r, timeout=20) as rep:
            brut = rep.read()
            return rep.status, (json.loads(brut) if brut else None)
    except urllib.error.HTTPError as e:
        brut = e.read()
        try:
            return e.code, (json.loads(brut) if brut else None)
        except ValueError:
            return e.code, None


def consigner(etiquette, jeton):
    """Ajoute un jeton émis au fichier KZ_JETONS (mode 600), s'il est demandé."""
    chemin = os.environ.get("KZ_JETONS")
    if chemin and jeton:
        fd = os.open(chemin, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o600)
        with os.fdopen(fd, "a", encoding="utf-8") as f:
            f.write(f"{etiquette}\t{jeton}\n")


def jeton_personne(n):
    s, v = http("POST", f"{KC}/realms/{ROYAUME}/protocol/openid-connect/token",
                {"grant_type": "password", "client_id": "os-personne",
                 "username": f"personne-fictive-{n}", "password": os.environ[f"KZ_MDP_{n}"]}, forme="form")
    if s != 200:
        raise Decu(f"jeton de personne-fictive-{n} : HTTP {s}")
    consigner(f"jeton d'accès de personne-fictive-{n}", v["access_token"])
    consigner(f"jeton de rafraîchissement de personne-fictive-{n}", v.get("refresh_token"))
    return v["access_token"], v.get("refresh_token")


def jeton_agent():
    s, v = http("POST", f"{KC}/realms/{ROYAUME}/protocol/openid-connect/token",
                {"grant_type": "client_credentials", "client_id": "os-agent",
                 "client_secret": os.environ["KZ_SECRET_AGENT"]}, forme="form")
    if s != 200:
        raise Decu(f"jeton du client agent : HTTP {s}")
    consigner("jeton d'accès du client agent", v["access_token"])
    return v["access_token"]


def cmd(type_, charge, message=None):
    return {"message_id": str(message or uuid.uuid4()), "type": type_, "version": 1, "charge": charge}


def proposer(p, message=None):
    return cmd("associe.rfc.Proposer", {"proposition_id": p,
               "sujet": {"espace": "doctrine", "identifiant": "doctrine-fictive-1"}}, message)


def consentir(p):
    return cmd("associe.rfc.Consentir", {"proposition_id": p, "consentement": "consentir"})


def envoyer(jeton, c):
    return http("POST", f"{OS}/v1/commandes", c, jeton)


def verification(flux_type, f, jeton):
    s, v = http("GET", f"{OS}/v1/audit/{flux_type}/{f}/verification", jeton=jeton)
    if s != 200:
        raise Decu(f"vérification de {flux_type} : HTTP {s}")
    return v


def faits_du_flux(f, jeton):
    """Tous les faits de la vue pour le flux `f` (pages de 200)."""
    vus, apres = [], None
    for _ in range(1000):
        q = "?limite=200" + (f"&apres={apres}" if apres is not None else "")
        s, page = http("GET", f"{OS}/v1/faits{q}", jeton=jeton)
        if s != 200:
            raise Decu(f"lecture des faits : HTTP {s}")
        vus += [x for x in page["faits"] if x["flux_id"] == f]
        if page.get("suivant") is None:
            return vus
        apres = page["suivant"]
    raise Decu("lecture des faits : plus de 1000 pages")


def etat_vu(f, jeton, attendu, delai=10):
    debut = time.time()
    while time.time() - debut < delai:
        faits = faits_du_flux(f, jeton)
        if faits and faits[-1]["etat"] == attendu:
            return True
        time.sleep(0.5)
    return False


def code(v):
    return (v or {}).get("code")


def refus(j):
    """Flux 4 : sans jeton, et un vrai jeton du royaume dont la signature est altérée."""
    print("▶ flux 4 : sans jeton, jeton forgé")
    s, r = envoyer(None, proposer(str(uuid.uuid4())))
    attendre(s == 401 and code(r) == "jeton_absent", "sans jeton : 401 jeton_absent")
    tete, charge, sig = j.split(".")
    forge = ".".join([tete, charge, ("A" if sig[0] != "A" else "B") + sig[1:]])
    s, r = envoyer(forge, proposer(str(uuid.uuid4())))
    attendre(s == 401 and code(r) == "jeton_invalide", "jeton à signature altérée : 401 jeton_invalide")


def flux():
    j1, rafraichir1 = jeton_personne(1)
    j2, _ = jeton_personne(2)

    print("▶ flux 1 : proposer, consentir, chaîne intacte, fait « consentie »")
    p = str(uuid.uuid4())
    s, a = envoyer(j1, proposer(p))
    attendre(s == 202 and a and a.get("doublon") is False, "proposition acceptée par un vrai jeton du royaume (202)")
    s, _ = envoyer(j2, consentir(p))
    attendre(s == 202, "consentement d'un autre associé accepté (202)")
    v = verification("associe.rfc", p, j1)
    attendre(v["resultat"] == "intacte" and v["entrees"] == 2, "chaîne du flux rejouée depuis la base : intacte, 2 entrées signées")
    attendre(etat_vu(p, j1, "consentie"), "la vue rend le fait « consentie »")

    print("▶ flux 2 : conflit, pas d'escalade sans décision humaine nommée, escalade décidée")
    c = str(uuid.uuid4())
    s, _ = envoyer(j1, cmd("associe.conflit.Signaler", {"conflit_id": c,
                   "objet": {"espace": "rfc", "identifiant": "rfc-fictive-1"}}))
    attendre(s == 202, "conflit signalé (202)")
    attendre(etat_vu(c, j1, "conflit_en_attente_de_decision"), "la vue rend « conflit_en_attente_de_decision »")
    citant = proposer(str(uuid.uuid4()))
    citant["charge"]["conflit_escalade"] = c
    s, r = envoyer(j1, citant)
    attendre(s == 422 and code(r) == "conflit_non_escalade", "proposition citant le conflit refusée : conflit_non_escalade")
    ja = jeton_agent()
    s, r = envoyer(ja, cmd("associe.conflit.DeciderEscalade", {"conflit_id": c, "decision": "escalader"}))
    attendre(s == 403 and code(r) == "acteur_non_humain", "décision d'un agent refusée : 403 acteur_non_humain (flux 4)")
    attendre(verification("associe.conflit", c, j1)["entrees"] == 1, "aucune entrée écrite par le refus")
    s, _ = envoyer(j2, cmd("associe.conflit.DeciderEscalade", {"conflit_id": c, "decision": "escalader"}))
    attendre(s == 202, "escalade décidée par un associé (202)")
    attendre(etat_vu(c, j1, "conflit_escalade"), "la vue rend « conflit_escalade »")

    refus(j1)

    canari = os.environ.get("KZ_CANARI")
    if canari:
        print("▶ charge hors forme portant un marqueur fictif : refusée sans écho (DoD 8)")
        c = proposer(str(uuid.uuid4()))
        c["charge"]["commentaire"] = canari
        s, r = envoyer(j1, c)
        attendre(400 <= s < 500 and canari not in json.dumps(r), f"refusée ({s} {code(r)}), réponse sans le marqueur")

    print("▶ flux 5 : doublon")
    q, m = str(uuid.uuid4()), uuid.uuid4()
    s1, a1 = envoyer(j1, proposer(q, m))
    s2, a2 = envoyer(j1, proposer(q, m))
    attendre(s1 == 202 and s2 == 202 and a1["doublon"] is False and a2["doublon"] is True,
             "le même message rejoué : accusé « doublon »")
    attendre(verification("associe.rfc", q, j1)["entrees"] == 1, "une seule entrée pour ce message")

    print("▶ révocation (A-14) : déconnexion Keycloak, puis la commande du jeton encore valide est refusée")
    s, _ = envoyer(j1, proposer(str(uuid.uuid4())))
    attendre(s == 202, "jeton de la session accepté avant la déconnexion")
    s, _ = http("POST", f"{KC}/realms/{ROYAUME}/protocol/openid-connect/logout",
                {"client_id": "os-personne", "refresh_token": rafraichir1}, forme="form")
    attendre(s in (200, 204), f"déconnexion de la session à Keycloak (HTTP {s})")
    debut, s, r = time.time(), 0, None
    while time.time() - debut < 15:
        s, r = envoyer(j1, proposer(str(uuid.uuid4())))
        if s == 401:
            break
        time.sleep(1)
    attendre(s == 401 and code(r) == "jeton_revoque", "commande du jeton de la session fermée : 401 jeton_revoque")
    s, _ = envoyer(j2, proposer(str(uuid.uuid4())))
    attendre(s == 202, "l'autre session n'est pas visée (202)")

    # Flux 3 : une proposition fraîche, retouchée ensuite en base par l'appelant.
    p3 = str(uuid.uuid4())
    s, _ = envoyer(j2, proposer(p3))
    s2, _ = envoyer(j2, consentir(p3))
    attendre(s == 202 and s2 == 202, "flux 3 : proposition de deux entrées prête à être retouchée")
    print(f"PROPOSITION-FLUX-3 {p3}")


def verifier(p, attendu):
    j, _ = jeton_personne(2)
    v = verification("associe.rfc", p, j)
    attendre(v["resultat"] == attendu, f"vérification du flux retouché : « {v['resultat']} » (attendu « {attendu} »)")


def ecrire():
    j1, _ = jeton_personne(1)
    j2, _ = jeton_personne(2)
    p = str(uuid.uuid4())
    s, _ = envoyer(j1, proposer(p))
    s2, _ = envoyer(j2, consentir(p))
    attendre(s == 202 and s2 == 202, "proposition et consentement acceptés (202)")
    v = verification("associe.rfc", p, j1)
    attendre(v["resultat"] == "intacte" and v["entrees"] == 2, "chaîne de la proposition : intacte, 2 entrées")
    print(f"PROPOSITION {p}")


def relire(p, entrees):
    j, _ = jeton_personne(2)
    v = verification("associe.rfc", p, j)
    attendre(v["resultat"] == "intacte" and v["entrees"] == entrees,
             f"proposition {p} : « {v['resultat']} », {v['entrees']} entrée(s) (attendu : intacte, {entrees})")


def signataire_absent():
    j, _ = jeton_personne(2)
    s, r = envoyer(j, proposer(str(uuid.uuid4())))
    attendre(s == 503 and code(r) == "signataire_indisponible", f"OpenBao scellé : HTTP {s} {code(r)} (attendu 503 signataire_indisponible)")


def main(argv):
    try:
        if argv[:1] == ["flux"]:
            flux()
        elif argv[:1] == ["refus"]:
            refus(jeton_personne(1)[0])
        elif argv[:1] == ["verifier"] and len(argv) == 3:
            verifier(argv[1], argv[2])
        elif argv[:1] == ["ecrire"]:
            ecrire()
        elif argv[:1] == ["relire"] and len(argv) == 2:
            relire(argv[1], 2)
        elif argv[:1] == ["absente"] and len(argv) == 2:
            relire(argv[1], 0)
        elif argv[:1] == ["signataire-absent"]:
            signataire_absent()
        else:
            print(__doc__)
            return 2
    except Decu as e:
        print(f"flux: 🔴 {e}")
        return 1
    except (urllib.error.URLError, OSError, KeyError, ValueError) as e:
        print(f"flux: 🔴 {type(e).__name__}")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
