#!/usr/bin/env python3
"""Sondes réseau de la story 4.1 (DoD 3), toutes déduites de deploiement/plomberie/flux.yaml.

Les sondes portent les étiquettes déclarées des pods (flux.yaml, bloc `pods`), pas celles des vraies
briques : elles prouvent les politiques, pas les charts. Chaque sonde serveur écoute sur tous les
ports qui apparaissent dans un flux ; chaque sonde cliente tente tous les couples (pod, port), le DNS
interne et une sortie vers Internet. Le verdict compare au témoin (sans politique, tout passe) puis à
la déclaration (avec politiques, seuls les flux déclarés passent).

Modes :
  espaces  <rendu.yaml>                     ne garde que les Namespace d'un rendu Kustomize
  techniques <flux.yaml>                    espaces techniques (hors zones) de la déclaration
  serveurs <flux.yaml> <image>              pods serveurs + Services NodePort des flux du poste
  clients  <flux.yaml> <image> <pods.json> <phase>
                                            un Job par pod déclaré, cibles = IP des serveurs
  poste    <flux.yaml>                      cibles vues du poste : pod, NodePort, déclaré ou non
  sentinelle <flux.yaml> <pods.json>        un flux non déclaré : espace, pod source, IP, port
  juger    <flux.yaml> <phase> <résultats> <poste.txt>
                                            verdict ; code 1 si un écart
Le poste est essayé en HTTP (une réponse, quel que soit son code), jamais par `nc -z` : sur
127.0.0.1, le mandataire de Docker accepte toute connexion TCP d'un port publié, même sans rien
derrière (constaté le 2026-12-12 ; c'était la cause du faux constat de l'ancien arrêt A-7).
"""
import json
import sys

import yaml

SONDE = "kongruenz.coop/sonde"
ATTENTE_INSCRIPTION = 15  # s ; course constatée le 2026-12-12 (os-pg → garage refusé à 1 s du départ)
INTERNET = "1.1.1.1"  # [à confirmer] : toute adresse publique joignable du poste convient au témoin
DELAI = 2  # secondes, attente de connexion de nc
NODEPORT_BASE = 30080


def decl(chemin):
    """La déclaration, sans les applications d'essai (story D.1) : le gate `terrain` lève les zones,
    pas les applications ; leurs flux sont jugés au rendu (`--application`) et au smoke de leur
    livraison (harness/livrer-applications.sh)."""
    with open(chemin, encoding="utf-8") as f:
        d = yaml.safe_load(f)
    apps = set(d.get("applications") or {})
    hors = {n for n, p in d["pods"].items() if p["espace"] in apps}
    d["pods"] = {n: p for n, p in d["pods"].items() if n not in hors}
    bout_app = lambda b: not isinstance(b, dict) and b in hors
    d["flux"] = [f for f in d["flux"] if not (bout_app(f["de"]) or bout_app(f["vers"]))]
    return d


def ports_de(d):
    """Ports des flux entre pods (les sondes serveurs écoutent sur tous)."""
    return sorted({p["port"] for f in d["flux"] if not isinstance(f["vers"], dict) for p in f["ports"]})


def de_zone(d, pod):
    return d["pods"][pod]["espace"] in d["espaces"]


def cibles_testees(d):
    """{cible: (adresse, [ports])} : destinations hors pods (l'API), essayées sur leurs seuls ports
    déclarés (un autre port du nœud serait fermé même sans politique : le témoin ne prouverait rien)."""
    out = {}
    for f in d["flux"]:
        if isinstance(f["vers"], dict):
            c = f["vers"]["cible"]
            adr = d["cibles"][c]["cidr"].split("/")[0]
            out.setdefault(c, (adr, set()))[1].update(p["port"] for p in f["ports"])
    return {c: (a, sorted(ps)) for c, (a, ps) in sorted(out.items())}


def port_poste(d):
    """Port des flux venus du poste (un seul dans la matrice § 8 : 8080)."""
    return sorted({p["port"] for f in d["flux"] if isinstance(f["de"], dict) for p in f["ports"]})[0]


def poste_cibles(d):
    """Pods visés depuis le poste : ceux des flux déclarés `de: {origine: poste}`, plus un témoin
    non déclaré (le premier pod qui n'en reçoit aucun), chacun sur un NodePort fixe."""
    declares = sorted({f["vers"] for f in d["flux"] if isinstance(f["de"], dict)})
    autres = [p for p in sorted(d["pods"]) if p not in declares and de_zone(d, p)]
    cibles = declares + autres[:1]
    return [(p, NODEPORT_BASE + i, p in declares) for i, p in enumerate(cibles)]


def securite():
    return {"runAsNonRoot": True, "runAsUser": 65534, "runAsGroup": 65534,
            "allowPrivilegeEscalation": False, "readOnlyRootFilesystem": True,
            "capabilities": {"drop": ["ALL"]}, "seccompProfile": {"type": "RuntimeDefault"}}


def ressources():
    return {"requests": {"cpu": "10m", "memory": "16Mi"}, "limits": {"cpu": "100m", "memory": "32Mi"}}


def serveurs(d, image):
    ports, pp = ports_de(d), port_poste(d)
    # Le port du poste en avant-plan et verbeux (il journalise l'adresse source des requêtes HTTP),
    # les autres en arrière-plan.
    cmd = " ".join(f"httpd -p {p} -h /tmp;" for p in ports if p != pp) + f" exec httpd -f -vv -p {pp} -h /tmp"
    docs = []
    for nom, p in sorted(d["pods"].items()):
        docs.append({"apiVersion": "v1", "kind": "Pod",
                     "metadata": {"name": f"sonde-{nom}", "namespace": p["espace"],
                                  "labels": {**p["etiquettes"], SONDE: "serveur", "kongruenz.coop/pod": nom}},
                     "spec": {"automountServiceAccountToken": False, "enableServiceLinks": False,
                              "containers": [{"name": "serveur", "image": image, "command": ["sh", "-c", cmd],
                                              "ports": [{"containerPort": x} for x in ports],
                                              "securityContext": securite(), "resources": ressources()}]}})
    for nom, port, _ in poste_cibles(d):
        p = d["pods"][nom]
        docs.append({"apiVersion": "v1", "kind": "Service",
                     "metadata": {"name": f"sonde-poste-{nom}", "namespace": p["espace"], "labels": {SONDE: "service"}},
                     "spec": {"type": "NodePort", "externalTrafficPolicy": "Local",
                              "selector": {SONDE: "serveur", "kongruenz.coop/pod": nom},
                              "ports": [{"port": port_poste(d), "targetPort": port_poste(d), "nodePort": port}]}})
    return docs


def ips(pods_json):
    with open(pods_json, encoding="utf-8") as f:
        items = json.load(f)["items"]
    return {i["metadata"]["labels"]["kongruenz.coop/pod"]: i["status"]["podIP"] for i in items}


def clients(d, image, pods_json, phase):
    adr = ips(pods_json)
    docs = []
    for src, p in sorted(d["pods"].items()):
        lignes = [f"t {dst} {adr[dst]} {port}" for dst in sorted(d["pods"]) if dst != src for port in ports_de(d)]
        if de_zone(d, src):  # un espace technique n'a pas de politique : rien à prouver vers l'API
            lignes += [f"t {c} {a} {port}" for c, (a, ps) in cibles_testees(d).items() for port in ps]
        internet = [
            "d=$(date +%s); if nc -z -w " + str(DELAI) + f" {INTERNET} 443 2>/dev/null; then r=OK; else r=ECHEC; fi;"
            " echo \"INTERNET " + src + " $r $(( $(date +%s) - d ))\""] if de_zone(d, src) else []
        script = "\n".join([
            # kube-router inscrit l'IP d'un pod neuf dans ses ensembles avec retard : avant, un flux
            # déclaré échoue (en position fermée). On laisse au contrôleur le temps de l'inscrire.
            f"sleep {ATTENTE_INSCRIPTION}",
            "t() { d=$(date +%s); if nc -z -w " + str(DELAI) + " \"$2\" \"$3\" 2>/dev/null; then r=OK; else r=ECHEC; fi;"
            " echo \"R " + src + " $1 $3 $r $(( $(date +%s) - d ))\"; }",
            *lignes,
            "if nslookup kubernetes.default.svc.cluster.local >/dev/null 2>&1; then r=OK; else r=ECHEC; fi; echo \"DNS " + src + " $r\"",
            *internet,
            "echo FIN-SONDE",
        ])
        docs.append({"apiVersion": "batch/v1", "kind": "Job",
                     "metadata": {"name": f"client-{phase}-{src}", "namespace": p["espace"],
                                  "labels": {"kongruenz.coop/phase": phase}},
                     "spec": {"backoffLimit": 0, "ttlSecondsAfterFinished": 600,
                              "template": {"metadata": {"labels": {**p["etiquettes"], SONDE: "client", "kongruenz.coop/phase": phase}},
                                           "spec": {"restartPolicy": "Never", "automountServiceAccountToken": False,
                                                    "enableServiceLinks": False,
                                                    "containers": [{"name": "client", "image": image, "command": ["sh", "-c", script],
                                                                    "securityContext": securite(), "resources": ressources()}]}}}})
    return docs


def attendu(d):
    """{(src, dst, port): bool} avec politiques : seuls les flux déclarés passent, entre pods et vers
    les cibles hors pods (l'API) depuis un pod de zone."""
    ouverts = {(f["de"], f["vers"]["cible"] if isinstance(f["vers"], dict) else f["vers"], p["port"])
               for f in d["flux"] if not isinstance(f["de"], dict) for p in f["ports"]}
    att = {(s, t, port): (s, t, port) in ouverts
           for s in d["pods"] for t in d["pods"] if s != t for port in ports_de(d)}
    for c, (_, ps) in cibles_testees(d).items():
        for s in d["pods"]:
            if de_zone(d, s):
                att.update({(s, c, port): (s, c, port) in ouverts for port in ps})
    return att


def juger(d, phase, resultats, poste):
    ecarts, lignes = [], open(resultats, encoding="utf-8").read().splitlines()
    obtenu = {}
    dns, internet = {}, {}
    for ligne in lignes:
        x = ligne.split()
        if x[:1] == ["R"] and len(x) == 6:
            obtenu[(x[1], x[2], int(x[3]))] = (x[4] == "OK", int(x[5]))
        elif x[:1] == ["DNS"] and len(x) >= 3:
            dns[x[1]] = x[2] == "OK"
        elif x[:1] == ["INTERNET"] and len(x) >= 4:
            internet[x[1]] = (x[2] == "OK", int(x[3]))
    att = attendu(d)
    if set(obtenu) != set(att):
        ecarts.append(f"matrice incomplète : {len(obtenu)} essais lus, {len(att)} attendus")
    for k, ouvert in sorted(att.items()):
        if k not in obtenu:
            continue
        ok, duree = obtenu[k]
        voulu = True if phase == "temoin" else ouvert
        if ok != voulu:
            ecarts.append(f"{k[0]} → {k[1]}:{k[2]} : {'passe' if ok else 'échoue'} ({duree} s), "
                          f"{'déclaré' if ouvert else 'non déclaré'}, attendu {'passe' if voulu else 'échoue'}")
    if set(dns) != set(d["pods"]) or not all(dns.values()):
        ecarts.append(f"DNS interne : {dns}")
    for src, (ok, duree) in sorted(internet.items()):
        voulu = phase == "temoin"
        if ok != voulu:
            ecarts.append(f"Internet depuis {src} : {'passe' if ok else 'échoue'} ({duree} s), attendu {'passe' if voulu else 'échoue'}")
    zones = {p for p in d["pods"] if de_zone(d, p)}
    if set(internet) != zones:
        ecarts.append(f"Internet : {len(internet)} sondes lues sur {len(zones)} pods de zone")
    for ligne in open(poste, encoding="utf-8").read().splitlines():
        nom, port, declare, res = ligne.split()
        voulu = True if phase == "temoin" else declare == "declare"
        if (res == "OK") != voulu:
            ecarts.append(f"poste → {nom} (NodePort {port}, {declare}) : {res}, attendu {'OK' if voulu else 'ECHEC'}")
    refus = [v[1] for k, v in obtenu.items() if not v[0]]
    lents = sum(1 for x in refus if x >= DELAI)
    print(f"{phase} : {sum(1 for v in obtenu.values() if v[0])} passent, {len(refus)} échouent "
          f"({lents} par délai dépassé, {len(refus) - lents} par refus immédiat) ; DNS {sum(dns.values())}/{len(dns)} ; "
          f"Internet {sum(1 for v in internet.values() if v[0])}/{len(internet)} passent")
    for e in ecarts:
        print(f"ÉCART {e}")
    return 1 if ecarts else 0


def main(a):
    m = a[1]
    if m == "espaces":
        with open(a[2], encoding="utf-8") as f:
            docs = [x for x in yaml.safe_load_all(f) if x and x.get("kind") == "Namespace"]
    elif m == "techniques":
        # Espaces techniques (hors zones) : sans politique, mais Pod Security « restricted ».
        docs = [{"apiVersion": "v1", "kind": "Namespace",
                 "metadata": {"name": e, "labels": {"pod-security.kubernetes.io/enforce": "restricted"}}}
                for e in sorted(decl(a[2]).get("espaces_techniques") or {})]
    elif m == "serveurs":
        docs = serveurs(decl(a[2]), a[3])
    elif m == "clients":
        docs = clients(decl(a[2]), a[3], a[4], a[5])
    elif m == "poste":
        for nom, port, declare in poste_cibles(decl(a[2])):
            print(nom, port, "declare" if declare else "non-declare")
        return 0
    elif m == "sentinelle":
        d, adr = decl(a[2]), ips(a[3])
        s_, t, port = next(k for k, ouvert in sorted(attendu(d).items()) if not ouvert)
        print(d["pods"][s_]["espace"], f"sonde-{s_}", adr[t], port)
        return 0
    elif m == "juger":
        return juger(decl(a[2]), a[3], a[4], a[5])
    else:
        print(__doc__, file=sys.stderr)
        return 2
    print(yaml.safe_dump_all(docs, sort_keys=False, allow_unicode=True), end="")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
