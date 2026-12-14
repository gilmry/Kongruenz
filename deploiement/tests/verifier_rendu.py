#!/usr/bin/env python3
"""Contrôle du rendu (story 4.2, DoD 4) : le verdict sur les garde-fous est rendu ici, sur la
sortie de `helm template` et de `kustomize build`, pas dans les gabarits qui la produisent.

Modes :
  helm <rendu.yaml>                                 garde-fous d'un OS (architecture § 5)
  plomberie <rendu.yaml> --flux F --substrat S --zone N
                                                    refus par défaut, DNS, ouvertures déclarées
  plomberie <rendu.yaml> --flux F --substrat S --application A
                                                    même jugement pour l'instance d'une application
                                                    (story D.1) : son espace, et ses seules ouvertures
  source <chart>...                                 un OS n'écrit que des appels au socle
  autotest <rendu-helm> <rendu-plomberie> --flux F --substrat S --zone N
                                                    chaque règle, mutée une à une, doit rougir
  autotest-application <rendu-plomberie> --flux F --substrat S --application A
                                                    idem, règles de plomberie, instance d'application

Sortie : une ligne `REFUS <code> <ressource> : <motif>` par écart ; code de sortie 1 s'il y en a,
0 sinon, 2 sur erreur d'usage. Python 3 et PyYAML seulement.
"""
import copy
import re
import sys
from pathlib import Path

import yaml

ANNOT_GABARIT = "kongruenz.coop/gabarit"
ANNOT_SOCLE = "kongruenz.coop/socle"
ANNOT_SECRETS = "kongruenz.coop/cles-secretes"
ANNOT_FLUX = "kongruenz.coop/flux"
GENRES_SOCLE = {"Deployment", "Service", "ServiceAccount", "NetworkPolicy"}
GENRES_CHARGE = {"Deployment", "StatefulSet", "DaemonSet", "ReplicaSet", "Job", "CronJob", "Pod"}
GENRES_PLOMBERIE = {"Namespace", "NetworkPolicy", "ResourceQuota", "LimitRange"}
# Noms de variables qui ne portent jamais une valeur littérale : c'est une référence à un Secret.
NOM_SECRET = re.compile(r"(MOT_?DE_?PASSE|PASSWORD|PASSWD|SECRET|TOKEN|JETON|API_?KEY|CLE_?PRIVEE|PRIVATE_?KEY|CREDENTIAL)", re.I)
TOUT = {"0.0.0.0/0", "::/0"}


def charger(chemin):
    with open(chemin, encoding="utf-8") as f:
        return [d for d in yaml.safe_load_all(f) if d]


def nom(doc):
    m = doc.get("metadata") or {}
    ns = m.get("namespace")
    return f"{doc.get('kind')}/{(ns + '/') if ns else ''}{m.get('name')}"


def annotations(doc):
    return (doc.get("metadata") or {}).get("annotations") or {}


# --------------------------------------------------------------------------------------------
# Garde-fous d'un OS
# --------------------------------------------------------------------------------------------

def gabarit_de_pod(doc):
    """(métadonnées du gabarit de pod, spec de pod) d'une ressource de charge."""
    k = doc.get("kind")
    s = doc.get("spec") or {}
    if k == "Pod":
        return doc.get("metadata") or {}, s
    if k == "CronJob":
        t = ((s.get("jobTemplate") or {}).get("spec") or {}).get("template") or {}
    else:
        t = s.get("template") or {}
    return t.get("metadata") or {}, t.get("spec") or {}


def regles_conteneur(r, ref, c, pod_sc, cles_secretes):
    sc = c.get("securityContext") or {}
    nonroot = sc.get("runAsNonRoot", pod_sc.get("runAsNonRoot"))
    uid = sc.get("runAsUser", pod_sc.get("runAsUser"))
    if nonroot is not True or uid is None or uid == 0:
        r("racine", ref, f"runAsNonRoot={nonroot}, runAsUser={uid} : un utilisateur non racine explicite est exigé")
    if sc.get("privileged") is True or sc.get("allowPrivilegeEscalation") is not False:
        r("escalade", ref, "privileged doit être faux et allowPrivilegeEscalation explicitement faux")
    if sc.get("readOnlyRootFilesystem") is not True:
        r("ecriture-racine", ref, "readOnlyRootFilesystem doit être vrai")
    caps = sc.get("capabilities") or {}
    if "ALL" not in (caps.get("drop") or []) or caps.get("add"):
        r("capacites", ref, f"capabilities.drop doit contenir ALL et add rester vide ({caps})")
    seccomp = (sc.get("seccompProfile") or pod_sc.get("seccompProfile") or {}).get("type")
    if seccomp not in ("RuntimeDefault", "Localhost"):
        r("seccomp", ref, f"seccompProfile={seccomp} : RuntimeDefault attendu")
    res = c.get("resources") or {}
    for cle, code in (("requests", "requetes"), ("limits", "limites")):
        manque = [x for x in ("cpu", "memory") if not (res.get(cle) or {}).get(x)]
        if manque:
            r(code, ref, f"resources.{cle} sans {', '.join(manque)}")
    image = str(c.get("image") or "")
    fin = image.rsplit("/", 1)[-1]
    if "@sha256:" not in image and (":" not in fin or fin.endswith(":latest")):
        r("image-flottante", ref, f"image « {image} » sans étiquette fixe ni empreinte")
    for e in c.get("env") or []:
        n = e.get("name", "")
        if "value" in e and (NOM_SECRET.search(n) or n in cles_secretes):
            r("secret-en-valeur", ref, f"{n} porte une valeur littérale ; une clé secrète vient d'un Secret")
        if "valueFrom" in e and "secretKeyRef" in (e.get("valueFrom") or {}) and n not in cles_secretes:
            r("cles-secretes", ref, f"{n} lit un Secret sans figurer dans {ANNOT_SECRETS}")


def regles_charge(r, doc):
    ref = nom(doc)
    meta, spec = gabarit_de_pod(doc)
    pa = meta.get("annotations") or {}
    if ANNOT_SECRETS not in pa:
        r("cles-secretes", ref, f"le gabarit de pod ne déclare pas {ANNOT_SECRETS}")
    cles = {x for x in str(pa.get(ANNOT_SECRETS, "")).split(",") if x}
    if spec.get("automountServiceAccountToken") is not False:
        r("jeton-monte", ref, "automountServiceAccountToken doit être faux sur le pod")
    for h in ("hostNetwork", "hostPID", "hostIPC"):
        if spec.get(h):
            r("hote", ref, f"{h} est vrai")
    for v in spec.get("volumes") or []:
        if "hostPath" in v:
            r("hote", ref, f"volume hostPath « {v.get('name')} »")
    pod_sc = spec.get("securityContext") or {}
    conteneurs = [(t, c) for t in ("initContainers", "containers", "ephemeralContainers") for c in spec.get(t) or []]
    if not spec.get("containers"):
        r("hors-gabarit", ref, "aucun conteneur")
    for t, c in conteneurs:
        regles_conteneur(r, f"{ref}[{t}:{c.get('name')}]", c, pod_sc, cles)
        for e in c.get("env") or []:
            cles.discard(e.get("name"))  # une clé déclarée secrète en littéral est signalée plus haut
    if cles:
        r("cles-secretes", ref, f"clés déclarées secrètes sans référence : {sorted(cles)}")
    return meta


def selectionne(np, etiquettes):
    sel = (np.get("spec") or {}).get("podSelector") or {}
    if sel.get("matchExpressions"):
        return False
    return all(etiquettes.get(k) == v for k, v in (sel.get("matchLabels") or {}).items())


def verifier_helm(docs):
    out = []
    r = lambda code, ref, motif: out.append((code, ref, motif))
    pods = []
    for d in docs:
        k, ref, a = d.get("kind"), nom(d), annotations(d)
        if k not in GENRES_SOCLE:
            r("genre-non-permis", ref, f"le socle ne produit pas de {k}")
        if not str(a.get(ANNOT_GABARIT, "")).startswith("socle.") or ANNOT_SOCLE not in a:
            r("hors-gabarit", ref, "ressource écrite hors des gabarits du socle")
        if k == "Secret" and (d.get("data") or d.get("stringData")):
            r("secret-en-clair", ref, "un Secret porte des données dans le rendu")
        if k in GENRES_CHARGE:
            meta = regles_charge(r, d)
            pods.append((ref, meta.get("labels") or {}))
        if k == "ServiceAccount" and d.get("automountServiceAccountToken") is not False:
            r("jeton-monte", ref, "automountServiceAccountToken doit être faux sur le compte")
        if k == "Service" and (d.get("spec") or {}).get("type", "ClusterIP") != "ClusterIP":
            r("exposition", ref, f"type {(d.get('spec') or {}).get('type')} : ClusterIP seulement")
        if k == "NetworkPolicy":
            s = d.get("spec") or {}
            if s.get("egress"):
                r("sortie-ouverte", ref, "un OS n'ouvre aucune sortie ; les ouvertures sont dans la plomberie")
            if s.get("ingress"):
                r("entree-ouverte", ref, "un OS n'ouvre aucune entrée ; les ouvertures sont dans la plomberie")
            if sorted(s.get("policyTypes") or []) != ["Egress", "Ingress"]:
                r("non-isole", ref, "la politique de l'OS doit isoler en entrée et en sortie")
    nps = [d for d in docs if d.get("kind") == "NetworkPolicy"]
    for ref, et in pods:
        if not any(selectionne(np, et) and sorted((np.get("spec") or {}).get("policyTypes") or []) == ["Egress", "Ingress"] for np in nps):
            r("non-isole", ref, "aucune politique du rendu n'isole ce pod")
    return out


# --------------------------------------------------------------------------------------------
# Plomberie
# --------------------------------------------------------------------------------------------

def normaliser(spec):
    """Forme canonique d'une spec de NetworkPolicy (ordre des listes sans importance)."""
    def regle(x):
        x = copy.deepcopy(x)
        for cle in ("to", "from"):
            if cle in x:
                x[cle] = sorted(x[cle], key=lambda p: yaml.safe_dump(p, sort_keys=True))
        if "ports" in x:
            x["ports"] = sorted(x["ports"], key=lambda p: (p.get("protocol", "TCP"), str(p.get("port"))))
            for p in x["ports"]:
                p.setdefault("protocol", "TCP")
        return x
    s = copy.deepcopy(spec or {})
    s["policyTypes"] = sorted(s.get("policyTypes") or [])
    for cle in ("ingress", "egress"):
        if cle in s:
            s[cle] = sorted((regle(x) for x in s[cle]), key=lambda x: yaml.safe_dump(x, sort_keys=True))
    return yaml.safe_dump(s, sort_keys=True)


# Substrats où chaque zone a sa grappe (étapes 6 et 7 de la RFC) : un flux entre zones n'y est pas
# une NetworkPolicy, il n'est pas rendu (arrêt A-3).
SUBSTRATS_ECLATES = {"zones-eclatees", "federation"}


def bout(decl, ref, sens):
    """(zone ou None, règle de pair) d'un bout de flux. Zone None : origine hors grappe, pod d'un
    espace technique, ou cible hors pods ; aucune politique n'est attendue de ce côté-là."""
    if isinstance(ref, dict):
        if sens == "de":
            return None, {"ipBlock": {"cidr": decl["origines"][ref["origine"]]["cidr"]}}
        return None, {"ipBlock": {"cidr": decl["cibles"][ref["cible"]]["cidr"]}}
    p = decl["pods"][ref]
    apps = decl.get("applications") or {}
    z = (decl["espaces"][p["espace"]]["zone"] if p["espace"] in decl["espaces"]
         else apps[p["espace"]]["zone"] if p["espace"] in apps else None)
    if z is None and p["espace"] not in (decl.get("espaces_techniques") or {}):
        raise SystemExit(f"flux.yaml : le pod {ref} vit dans un espace inconnu ({p['espace']})")
    return z, {"namespaceSelector": {"matchLabels": {"kubernetes.io/metadata.name": p["espace"]}},
               "podSelector": {"matchLabels": p["etiquettes"]}}


def application_du_flux(decl, f):
    """L'application que touche un flux (story D.1), ou None. Un flux entre deux applications n'est
    pas prévu : refusé à la lecture de la déclaration."""
    apps = decl.get("applications") or {}
    a = {decl["pods"][b]["espace"] for b in (f["de"], f["vers"]) if not isinstance(b, dict)} & set(apps)
    if len(a) > 1:
        raise SystemExit(f"flux.yaml : le flux {f['id']} relie deux applications ({sorted(a)}), non prévu")
    return a.pop() if a else None


def attendues(decl, substrat, zone, application=None):
    """Politiques d'ouverture attendues pour une zone d'une instance, recalculées depuis flux.yaml
    sans passer par le générateur. Renvoie ({(espace, nom): (id, spec)}, [flux non rendus]).
    Sans `application` : les flux qui ne touchent aucune application, côtés de la zone seulement.
    Avec : les seuls flux de cette application, des deux côtés quelle que soit la zone (story D.1)."""
    pods = decl["pods"]
    att, non_rendus = {}, []
    for f in decl["flux"]:
        i = f["id"]
        if application_du_flux(decl, f) != application:
            continue
        ports = [{"protocol": p["protocole"], "port": p["port"]} for p in f["ports"]]
        zs, pair_src = bout(decl, f["de"], "de")
        zv, pair_dst = bout(decl, f["vers"], "vers")
        if substrat in SUBSTRATS_ECLATES and zs is not None and zv is not None and zs != zv:
            if zone in (zs, zv):
                non_rendus.append(i)
            continue
        if application is not None:  # les deux côtés de chaque flux de l'application
            zone = None
        if zv is not None and (zone is None or zv == zone):
            v = pods[f["vers"]]
            att[(v["espace"], f"{i}-entree")] = (i, {"podSelector": {"matchLabels": v["etiquettes"]},
                                                     "policyTypes": ["Ingress"],
                                                     "ingress": [{"from": [pair_src], "ports": ports}]})
        if zs is not None and (zone is None or zs == zone):
            s = pods[f["de"]]
            att[(s["espace"], f"{i}-sortie")] = (i, {"podSelector": {"matchLabels": s["etiquettes"]},
                                                     "policyTypes": ["Egress"],
                                                     "egress": [{"to": [pair_dst], "ports": ports}]})
    return att, sorted(set(non_rendus))


REFUS_PAR_DEFAUT = {"podSelector": {}, "policyTypes": ["Ingress", "Egress"]}
DNS_SORTANT = {"podSelector": {}, "policyTypes": ["Egress"],
               "egress": [{"to": [{"namespaceSelector": {"matchLabels": {"kubernetes.io/metadata.name": "kube-system"}},
                                   "podSelector": {"matchLabels": {"k8s-app": "kube-dns"}}}],
                           "ports": [{"protocol": "UDP", "port": 53}, {"protocol": "TCP", "port": 53}]}]}


def verifier_plomberie(docs, decl, substrat, zone, application=None):
    """Plomberie d'une zone, ou d'une application (story D.1) : son seul espace, plus ses
    ouvertures posées côté brique dans l'espace d'une famille, et rien d'autre dans ces espaces-là."""
    out = []
    r = lambda code, ref, motif: out.append((code, ref, motif))
    if application is not None:
        apps = decl.get("applications") or {}
        if application not in apps:
            raise SystemExit(f"flux.yaml : application inconnue « {application} »")
        zone = apps[application]["zone"]
        espaces = [application]
    else:
        espaces = sorted(e for e, v in decl["espaces"].items() if v["zone"] == zone)
    index = {}
    for d in docs:
        if d.get("kind") not in GENRES_PLOMBERIE:
            r("genre-non-permis", nom(d), "la plomberie ne porte que espaces, politiques, quotas et bornes")
        m = d.get("metadata") or {}
        index[(d.get("kind"), m.get("namespace") or "", m.get("name"))] = d
    for e in espaces:
        ns = index.get(("Namespace", "", e))
        et = ((ns or {}).get("metadata") or {}).get("labels") or {}
        if ns is None or et.get("kongruenz.coop/zone") != f"z{zone}" or et.get("pod-security.kubernetes.io/enforce") != "restricted":
            r("espace", f"Namespace/{e}", "espace absent, mal zoné ou sans Pod Security « restricted »")
        rpd = index.get(("NetworkPolicy", e, "refus-par-defaut"))
        if rpd is None or normaliser(rpd.get("spec")) != normaliser(REFUS_PAR_DEFAUT):
            r("refus-par-defaut", f"NetworkPolicy/{e}/refus-par-defaut", "absente ou différente d'un refus total en entrée et en sortie")
        dns = index.get(("NetworkPolicy", e, "dns-sortant"))
        if dns is None or normaliser(dns.get("spec")) != normaliser(DNS_SORTANT):
            r("dns-sortant", f"NetworkPolicy/{e}/dns-sortant", "absente ou différente de la seule sortie DNS vers kube-dns, 53")
        if ("ResourceQuota", e, "plafond") not in index or ("LimitRange", e, "defauts") not in index:
            r("plafond", f"Namespace/{e}", "ResourceQuota « plafond » ou LimitRange « defauts » absent")
    att, non_rendus = attendues(decl, substrat, zone, application)
    for (k, ns, n) in index:
        if k in ("Namespace",) and n not in espaces:
            r("espace", f"Namespace/{n}", "espace de noms hors de la zone déclarée")
        # Une application pose aussi le côté brique de ses ouvertures (ex. Garage, espace `donnees`) :
        # seulement ces politiques-là, jugées ci-dessous comme les autres.
        cote_brique = application is not None and k == "NetworkPolicy" and (ns, n) in att
        if k != "Namespace" and ns not in espaces and not cote_brique:
            r("espace", f"{k}/{ns}/{n}", "ressource hors des espaces de la zone")
    for (k, ns, n), d in index.items():
        if k != "NetworkPolicy" or n in ("refus-par-defaut", "dns-sortant"):
            continue
        if (ns, n) not in att:
            r("ouverture-non-declaree", f"NetworkPolicy/{ns}/{n}", "aucun flux de flux.yaml ne la justifie")
            continue
        i, spec = att[(ns, n)]
        if annotations(d).get(ANNOT_FLUX) != i or normaliser(d.get("spec")) != normaliser(spec):
            r("ouverture-differente", f"NetworkPolicy/{ns}/{n}", f"diffère de la déclaration du flux « {i} » (sélecteurs, sens, ports ou annotation)")
    for (ns, n), (i, _) in att.items():
        if ("NetworkPolicy", ns, n) not in index:
            r("ouverture-manquante", f"NetworkPolicy/{ns}/{n}", f"le flux déclaré « {i} » n'est pas rendu")
    return out, non_rendus


# --------------------------------------------------------------------------------------------
# Sources des charts : un OS n'écrit que des appels au socle
# --------------------------------------------------------------------------------------------

COMMENTAIRE = re.compile(r"\{\{-?\s*/\*.*?\*/\s*-?\}\}", re.S)
APPEL = re.compile(r'\{\{-?\s*include\s+"socle\.[a-z]+"\s+\.\s*-?\}\}')
DEFINE_SOCLE = re.compile(r'define\s+"socle\.')


VERSION_EXACTE = re.compile(r"^\d+\.\d+\.\d+$")


def verifier_version_socle(chart):
    """Un OS dépend d'une version PRÉCISE du socle, égale à celle du socle désigné : ni plage
    (^, ~, >=, x, *, ||), ni version absente. Sinon une montée du socle changerait les garde-fous
    sans que l'OS l'ait demandé."""
    meta = chart / "Chart.yaml"
    if not meta.is_file():
        return []
    deps = [x for x in (yaml.safe_load(meta.read_text(encoding="utf-8")) or {}).get("dependencies") or [] if x.get("name") == "socle"]
    out = []
    for dep in deps:
        v = str(dep.get("version", "")).strip()
        ref = f"{chart.name}/Chart.yaml"
        if not VERSION_EXACTE.match(v):
            out.append(("source:version-socle", ref, f"dépendance au socle sans version précise : « {v or 'absente'} »"))
            continue
        depot = str(dep.get("repository", ""))
        if depot.startswith("file://"):
            cible = (chart / depot[len("file://"):] / "Chart.yaml")
            reelle = str((yaml.safe_load(cible.read_text(encoding="utf-8")) or {}).get("version", "")) if cible.is_file() else ""
            if reelle != v:
                out.append(("source:version-socle", ref, f"socle {v} demandé, {reelle or 'introuvable'} désigné"))
    return out


def verifier_source(charts):
    out = []
    for chart in charts:
        chart = Path(chart)
        out.extend(verifier_version_socle(chart))
        tpl = chart / "templates"
        for f in sorted(tpl.rglob("*")) if tpl.is_dir() else []:
            if not f.is_file():
                continue
            texte = f.read_text(encoding="utf-8")
            ref = f"{chart.name}/{f.relative_to(chart)}"
            if DEFINE_SOCLE.search(texte):
                out.append(("source:define-socle", ref, "redéfinit un gabarit du socle (Helm ferait gagner cette définition)"))
                continue
            reste = APPEL.sub("", COMMENTAIRE.sub("", texte))
            reste = "\n".join(l for l in reste.splitlines() if l.strip() not in ("", "---"))
            if reste.strip():
                out.append(("source:hors-socle", ref, "contient autre chose que des appels aux gabarits du socle"))
        for f in sorted(chart.rglob("*")):
            # Les archives de dépendances (charts/*.tgz) sont produites par `helm dependency build`.
            if f.is_file() and f.suffix in (".tpl", ".yaml", ".yml") and "templates" not in f.parts and DEFINE_SOCLE.search(f.read_text(encoding="utf-8", errors="replace")):
                out.append(("source:define-socle", f"{chart.name}/{f.relative_to(chart)}", "redéfinit un gabarit du socle"))
    return out


# --------------------------------------------------------------------------------------------
# Autotest : chaque règle, mutée seule sur un rendu conforme, doit rougir avec son code
# --------------------------------------------------------------------------------------------

def _charge(docs):
    return next(d for d in docs if d["kind"] == "Deployment")


def _pod(docs):
    return _charge(docs)["spec"]["template"]["spec"]


def _c(docs):
    return _pod(docs)["containers"][0]


def _sc(docs):
    return _c(docs)["securityContext"]


def _np(docs):
    return next(d for d in docs if d["kind"] == "NetworkPolicy")


def _ajouter(doc):
    return lambda docs: docs.append(doc)


MUTATIONS_HELM = [
    ("racine : utilisateur 0", {"racine"}, lambda d: _sc(d).update(runAsUser=0)),
    ("racine : runAsNonRoot retiré", {"racine"}, lambda d: (_sc(d).pop("runAsNonRoot"), _pod(d)["securityContext"].pop("runAsNonRoot"))),
    ("escalade permise", {"escalade"}, lambda d: _sc(d).update(allowPrivilegeEscalation=True)),
    ("conteneur privilégié", {"escalade"}, lambda d: _sc(d).update(privileged=True)),
    ("racine en écriture", {"ecriture-racine"}, lambda d: _sc(d).update(readOnlyRootFilesystem=False)),
    ("capacité ajoutée", {"capacites"}, lambda d: _sc(d)["capabilities"].update(add=["NET_ADMIN"])),
    ("drop ALL retiré", {"capacites"}, lambda d: _sc(d)["capabilities"].update(drop=[])),
    ("seccomp Unconfined", {"seccomp"}, lambda d: (_sc(d).update(seccompProfile={"type": "Unconfined"}))),
    ("limites retirées", {"limites"}, lambda d: _c(d)["resources"].pop("limits")),
    ("requête mémoire retirée", {"requetes"}, lambda d: _c(d)["resources"]["requests"].pop("memory")),
    ("conteneur d'init sans ressources", {"limites", "requetes"},
     lambda d: _pod(d).update(initContainers=[{k: v for k, v in copy.deepcopy(_c(d)).items() if k not in ("resources", "env")}])),
    ("jeton monté sur le pod", {"jeton-monte"}, lambda d: _pod(d).update(automountServiceAccountToken=True)),
    ("jeton monté sur le compte", {"jeton-monte"}, lambda d: next(x for x in d if x["kind"] == "ServiceAccount").pop("automountServiceAccountToken")),
    ("réseau de l'hôte", {"hote"}, lambda d: _pod(d).update(hostNetwork=True)),
    ("volume hostPath", {"hote"}, lambda d: _pod(d)["volumes"].append({"name": "h", "hostPath": {"path": "/"}})),
    ("image latest", {"image-flottante"}, lambda d: _c(d).update(image="registre.invalid/x:latest")),
    ("image sans étiquette", {"image-flottante"}, lambda d: _c(d).update(image="registre.invalid/x")),
    ("secret en littéral sous un nom de secret", {"secret-en-valeur"}, lambda d: _c(d)["env"].append({"name": "KZ_MOT_DE_PASSE", "value": "fictif"})),
    ("clé déclarée secrète en littéral", {"secret-en-valeur"},
     lambda d: [e.update(value="fictif") or e.pop("valueFrom") for e in _c(d)["env"] if e["name"] == "KZ_BASE_URL"]),
    ("déclaration des clés secrètes retirée", {"cles-secretes"}, lambda d: _charge(d)["spec"]["template"]["metadata"]["annotations"].pop(ANNOT_SECRETS)),
    ("marque du gabarit retirée", {"hors-gabarit"}, lambda d: next(x for x in d if x["kind"] == "Service")["metadata"]["annotations"].pop(ANNOT_GABARIT)),
    ("genre que le socle ne produit pas", {"genre-non-permis"},
     _ajouter({"apiVersion": "rbac.authorization.k8s.io/v1", "kind": "ClusterRoleBinding", "metadata": {"name": "x", "annotations": {ANNOT_GABARIT: "socle.deployment", ANNOT_SOCLE: "0.1.0"}}})),
    ("Secret en clair", {"secret-en-clair", "genre-non-permis"},
     _ajouter({"apiVersion": "v1", "kind": "Secret", "metadata": {"name": "x", "annotations": {ANNOT_GABARIT: "socle.deployment", ANNOT_SOCLE: "0.1.0"}}, "stringData": {"k": "fictif"}})),
    ("Service NodePort", {"exposition"}, lambda d: next(x for x in d if x["kind"] == "Service")["spec"].update(type="NodePort")),
    ("sortie ouverte", {"sortie-ouverte"}, lambda d: _np(d)["spec"].update(egress=[{}])),
    ("sortie vers tout Internet", {"sortie-ouverte"}, lambda d: _np(d)["spec"].update(egress=[{"to": [{"ipBlock": {"cidr": "0.0.0.0/0"}}]}])),
    ("entrée ouverte", {"entree-ouverte"}, lambda d: _np(d)["spec"].update(ingress=[{}])),
    ("isolation retirée", {"non-isole"}, lambda d: d.remove(_np(d))),
    ("isolation en entrée seulement", {"non-isole"}, lambda d: _np(d)["spec"].update(policyTypes=["Ingress"])),
]


def _np_plb(nom_):
    return lambda d: next(x for x in d if x["kind"] == "NetworkPolicy" and x["metadata"]["name"] == nom_)


def _premiere_ouverture(d):
    return next(x for x in d if x["kind"] == "NetworkPolicy" and ANNOT_FLUX in annotations(x))


MUTATIONS_PLOMBERIE = [
    ("refus par défaut retiré", {"refus-par-defaut"}, lambda d: d.remove(_np_plb("refus-par-defaut")(d))),
    ("refus par défaut assorti d'une sortie", {"refus-par-defaut"}, lambda d: _np_plb("refus-par-defaut")(d)["spec"].update(egress=[{}])),
    ("refus par défaut en entrée seulement", {"refus-par-defaut"}, lambda d: _np_plb("refus-par-defaut")(d)["spec"].update(policyTypes=["Ingress"])),
    ("DNS élargi à tout port", {"dns-sortant"}, lambda d: _np_plb("dns-sortant")(d)["spec"]["egress"][0].pop("ports")),
    ("ouverture déclarée retirée", {"ouverture-manquante"}, lambda d: d.remove(_premiere_ouverture(d))),
    ("ouverture non déclarée", {"ouverture-non-declaree"},
     lambda d: d.append({**copy.deepcopy(_premiere_ouverture(d)), "metadata": {**copy.deepcopy(_premiere_ouverture(d)["metadata"]), "name": "raccourci"}})),
    ("ouverture : port changé", {"ouverture-differente"},
     lambda d: [r_.update(ports=[{"protocol": "TCP", "port": 1}]) for r_ in (_premiere_ouverture(d)["spec"].get("ingress") or _premiere_ouverture(d)["spec"].get("egress"))]),
    ("ouverture : sélecteur élargi", {"ouverture-differente"}, lambda d: _premiere_ouverture(d)["spec"].update(podSelector={})),
    ("ouverture : sens inversé", {"ouverture-differente"}, lambda d: _premiere_ouverture(d)["spec"].update(policyTypes=["Ingress", "Egress"])),
    ("ouverture vers tout Internet", {"ouverture-differente"},
     lambda d: _premiere_ouverture(d)["spec"].update(egress=[{"to": [{"ipBlock": {"cidr": "0.0.0.0/0"}}]}])),
    ("quota retiré", {"plafond"}, lambda d: d.remove(next(x for x in d if x["kind"] == "ResourceQuota"))),
    ("Pod Security relâché", {"espace"},
     lambda d: next(x for x in d if x["kind"] == "Namespace")["metadata"]["labels"].update({"pod-security.kubernetes.io/enforce": "privileged"})),
    ("charge glissée dans la plomberie", {"genre-non-permis"},
     lambda d: d.append({"apiVersion": "apps/v1", "kind": "Deployment",
                         "metadata": {"name": "x", "namespace": next(x for x in d if x["kind"] == "Namespace")["metadata"]["name"]}})),
]


def _ouverture_ou_rien(d, predicat):
    return next((x for x in d if x["kind"] == "NetworkPolicy" and ANNOT_FLUX in annotations(x) and predicat(x)), None)


def _vers_cible(x):
    return any("ipBlock" in t for r_ in (x["spec"].get("egress") or []) for t in r_.get("to") or [])


def _vers_sauvegardes(x):
    return annotations(x).get(ANNOT_FLUX) == "cnpg-vers-sauvegardes" and _vers_cible(x)


def _depuis_technique(x, techniques):
    return any(((t.get("namespaceSelector") or {}).get("matchLabels") or {}).get("kubernetes.io/metadata.name") in techniques
               for r_ in (x["spec"].get("ingress") or []) for t in r_.get("from") or [])


def mutations_bouts(techniques):
    """Mutations des bouts ajoutés en 4.3 (cibles hors pods, espaces techniques) : sans objet dans
    une zone qui n'en a pas (la zone 1 de la tranche), présentes dans la zone 2."""
    def elargir_cible(d):
        x = _ouverture_ou_rien(d, _vers_cible)
        x["spec"]["egress"][0]["to"][0]["ipBlock"]["cidr"] = "172.28.0.0/16"
    def oublier_espace_technique(d):
        x = _ouverture_ou_rien(d, lambda y: _depuis_technique(y, techniques))
        x["spec"]["ingress"][0]["from"][0].pop("namespaceSelector")
    return [
        ("ouverture vers l'API élargie au réseau", {"ouverture-differente"}, elargir_cible, lambda d: _ouverture_ou_rien(d, _vers_cible)),
        ("espace technique oublié (tout espace)", {"ouverture-differente"}, oublier_espace_technique,
         lambda d: _ouverture_ou_rien(d, lambda y: _depuis_technique(y, techniques))),
    ]


def mutations_sauvegardes():
    """Story 4.6 (ADR-020) : la seule sortie hors grappe de la base, vers le Garage de sauvegarde ;
    présente dans la zone 1 (run-rendu.sh l'exige), sans objet ailleurs."""
    def sauvegardes_vers_internet(d):
        x = _ouverture_ou_rien(d, _vers_sauvegardes)
        x["spec"]["egress"][0]["to"][0]["ipBlock"]["cidr"] = "0.0.0.0/0"
    return [("sortie vers le Garage de sauvegarde élargie à Internet", {"ouverture-differente"}, sauvegardes_vers_internet,
             lambda d: _ouverture_ou_rien(d, _vers_sauvegardes))]


def autotest(helm_docs, plb_docs, decl, substrat, zone):
    echecs = 0
    if verifier_helm(helm_docs):
        print("AUTOTEST ÉCHEC : le rendu Helm de référence n'est pas conforme", file=sys.stderr)
        return 1
    if verifier_plomberie(plb_docs, decl, substrat, zone)[0]:
        print("AUTOTEST ÉCHEC : le rendu de plomberie de référence n'est pas conforme", file=sys.stderr)
        return 1
    techniques = set(decl.get("espaces_techniques") or {})
    jeux = [("helm", helm_docs, MUTATIONS_HELM, lambda d: verifier_helm(d)),
            ("plomberie", plb_docs, MUTATIONS_PLOMBERIE, lambda d: verifier_plomberie(d, decl, substrat, zone)[0]),
            ("bouts", plb_docs, mutations_bouts(techniques), lambda d: verifier_plomberie(d, decl, substrat, zone)[0]),
            ("sauvegardes", plb_docs, mutations_sauvegardes(), lambda d: verifier_plomberie(d, decl, substrat, zone)[0])]
    total = 0
    for genre, ref, mutations, verifier in jeux:
        for libelle, attendus, muter, *present in mutations:
            if present and not present[0](ref):
                print(f"autotest [{genre}] {libelle} : sans objet dans la zone {zone}")
                continue
            total += 1
            d = copy.deepcopy(ref)
            muter(d)
            codes = {c for c, _, _ in verifier(d)}
            if codes != attendus:
                echecs += 1
                print(f"AUTOTEST ÉCHEC [{genre}] {libelle} : attendu {sorted(attendus)}, obtenu {sorted(codes)}", file=sys.stderr)
            else:
                print(f"autotest [{genre}] {libelle} : rouge comme attendu {sorted(codes)}")
    codes_couverts = {c for _, a, *_ in MUTATIONS_HELM + MUTATIONS_PLOMBERIE for c in a}
    print(f"autotest : {total - echecs}/{total} mutations rougissent avec leur code ; {len(codes_couverts)} codes couverts")
    return 1 if echecs else 0


def autotest_application(plb_docs, decl, substrat, application):
    """Chaque règle de plomberie, mutée seule sur l'instance conforme d'une application, rougit."""
    v = lambda d: verifier_plomberie(d, decl, substrat, None, application)[0]
    if v(plb_docs):
        print("AUTOTEST ÉCHEC : le rendu de plomberie de référence de l'application n'est pas conforme", file=sys.stderr)
        return 1
    techniques = set(decl.get("espaces_techniques") or {})
    autre = next((e for e in decl["espaces"]), "os")

    def glisser_hors_espace(d):  # une politique de l'application posée dans un autre espace, non déclarée
        x = copy.deepcopy(_premiere_ouverture(d))
        x["metadata"] = {**x["metadata"], "namespace": autre, "name": "glissee"}
        d.append(x)

    def quota_cote_brique(d):  # autre chose qu'une ouverture déclarée dans l'espace d'une brique
        q = copy.deepcopy(next(x for x in d if x["kind"] == "ResourceQuota"))
        q["metadata"] = {**q["metadata"], "namespace": autre}
        d.append(q)
    def raccourci_dans_l_espace(d):  # une ouverture de plus, dans l'espace de l'application
        x = copy.deepcopy(next(y for y in d if y["kind"] == "NetworkPolicy" and ANNOT_FLUX in annotations(y)
                               and y["metadata"]["namespace"] == application))
        x["metadata"] = {**x["metadata"], "name": "raccourci"}
        d.append(x)
    generiques = [m for m in MUTATIONS_PLOMBERIE if m[0] != "ouverture non déclarée"]
    mutations = generiques + mutations_bouts(techniques) + [
        ("ouverture non déclarée dans l'espace de l'application", {"ouverture-non-declaree"}, raccourci_dans_l_espace),
        ("politique glissée dans l'espace d'une famille", {"espace", "ouverture-non-declaree"}, glisser_hors_espace),
        ("autre ressource dans l'espace d'une famille", {"espace"}, quota_cote_brique),
        ("espace de l'application mal zoné", {"espace"},
         lambda d: next(x for x in d if x["kind"] == "Namespace")["metadata"]["labels"].update({"kongruenz.coop/zone": "z2"})),
    ]
    echecs = total = 0
    for libelle, attendus, muter, *present in mutations:
        if present and not present[0](plb_docs):
            print(f"AUTOTEST ÉCHEC [application] {libelle} : sans objet pour {application}", file=sys.stderr)
            echecs += 1
            continue
        total += 1
        d = copy.deepcopy(plb_docs)
        muter(d)
        codes = {c for c, _, _ in v(d)}
        if codes != attendus:
            echecs += 1
            print(f"AUTOTEST ÉCHEC [application] {libelle} : attendu {sorted(attendus)}, obtenu {sorted(codes)}", file=sys.stderr)
        else:
            print(f"autotest [application] {libelle} : rouge comme attendu {sorted(codes)}")
    print(f"autotest {application} : {total - echecs}/{total} mutations rougissent avec leur code")
    return 1 if echecs else 0


def main(argv):
    if len(argv) < 2:
        print(__doc__, file=sys.stderr)
        return 2
    mode, args = argv[1], argv[2:]
    opts = {}
    pos = []
    i = 0
    while i < len(args):
        if args[i].startswith("--"):
            opts[args[i][2:]] = args[i + 1]
            i += 2
        else:
            pos.append(args[i])
            i += 1
    if mode == "helm":
        resultats = verifier_helm(charger(pos[0]))
    elif mode == "plomberie":
        decl = yaml.safe_load(open(opts["flux"], encoding="utf-8"))
        zone = int(opts["zone"]) if "zone" in opts else None
        resultats, non_rendus = verifier_plomberie(charger(pos[0]), decl, opts["substrat"], zone, opts.get("application"))
        for n in non_rendus:
            print(f"NON RENDU {n} : flux entre zones sur grappes éclatées (arrêt A-3)")
    elif mode == "source":
        resultats = verifier_source(pos)
    elif mode == "autotest-application":
        decl = yaml.safe_load(open(opts["flux"], encoding="utf-8"))
        return autotest_application(charger(pos[0]), decl, opts["substrat"], opts["application"])
    elif mode == "autotest":
        decl = yaml.safe_load(open(opts["flux"], encoding="utf-8"))
        return autotest(charger(pos[0]), charger(pos[1]), decl, opts["substrat"], int(opts["zone"]))
    else:
        print(__doc__, file=sys.stderr)
        return 2
    for code, ref, motif in resultats:
        print(f"REFUS {code} {ref} : {motif}")
    return 1 if resultats else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
