#!/usr/bin/env python3
"""Génère composants/ouvertures*/ depuis flux.yaml (une politique nommée par côté de flux), et
l'instance de plomberie de chaque application d'essai (story D.1) par environnement et substrat :
environnements/<env>/<substrat>/application-<app>/ (espace de l'application, ses ouvertures).

Usage : python3 deploiement/plomberie/generer-ouvertures.py <racine du dépôt>. Les fichiers produits
sont des sources versionnées ; le gate `rendu` ne fait pas confiance à ce script : il compare le
rendu Kustomize à la déclaration avec son propre code (deploiement/tests/verifier_rendu.py)."""
import yaml, os, sys
R = sys.argv[1]; P = f"{R}/deploiement/plomberie"
d = yaml.safe_load(open(f"{P}/flux.yaml"))
esp, pods, flux = d["espaces"], d["pods"], d["flux"]
apps = d.get("applications") or {}
def w(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True); open(path, "w").write(text)
def dump(o): return yaml.safe_dump(o, sort_keys=False, allow_unicode=True, default_flow_style=False)
ENT = "# Ouverture nommée d'après la matrice de l'architecture § 8, déclarée dans plomberie/flux.yaml.\n"
KZ = "apiVersion: kustomize.config.k8s.io/v1beta1\nkind: Kustomization\nresources:\n- networkpolicy.yaml\n"
zones = sorted({v["zone"] for v in esp.values()})
cote = {z: [] for z in zones}; intra = {z: [] for z in zones}; par_app = {a: [] for a in apps}
def zone_de(pod):
    e = pods[pod]["espace"]
    return esp[e]["zone"] if e in esp else apps[e]["zone"] if e in apps else None
def app_de(bout): return pods[bout]["espace"] if not isinstance(bout, dict) and pods[bout]["espace"] in apps else None
def selecteur(pod):
    return {"namespaceSelector": {"matchLabels": {"kubernetes.io/metadata.name": pods[pod]["espace"]}},
            "podSelector": {"matchLabels": pods[pod]["etiquettes"]}}
for f in flux:
    i = f["id"]; ports = [{"protocol": p["protocole"], "port": p["port"]} for p in f["ports"]]
    ann = {"kongruenz.coop/flux": i, "kongruenz.coop/matrice": f["matrice"]}
    de, vers = f["de"], f["vers"]
    # Un flux qui touche une application est rendu, des deux côtés, par la plomberie de
    # l'application, jamais par celle de la zone (flux.yaml, bloc `applications`).
    a = {x for x in (app_de(de), app_de(vers)) if x}
    assert len(a) <= 1, f"flux {i} entre deux applications : non prévu"
    app = a.pop() if a else None
    # Source : origine hors grappe (ipBlock), pod d'un espace technique (pas de politique de son
    # côté) ou pod de zone (politique de sortie). Destination : cible hors pods (ipBlock, pas de
    # politique de son côté) ou pod de zone (politique d'entrée).
    if isinstance(de, dict):
        regle_src, zsrc = {"ipBlock": {"cidr": d["origines"][de["origine"]]["cidr"]}}, None
    else:
        regle_src, zsrc = selecteur(de), zone_de(de)
    if isinstance(vers, dict):
        regle_dst, zdst = {"ipBlock": {"cidr": d["cibles"][vers["cible"]]["cidr"]}}, None
    else:
        regle_dst, zdst = selecteur(vers), zone_de(vers)
    if zsrc is not None:
        sortie = {"apiVersion": "networking.k8s.io/v1", "kind": "NetworkPolicy",
                  "metadata": {"name": i + "-sortie", "namespace": pods[de]["espace"], "annotations": ann},
                  "spec": {"podSelector": {"matchLabels": pods[de]["etiquettes"]}, "policyTypes": ["Egress"],
                           "egress": [{"to": [regle_dst], "ports": ports}]}}
        w(f"{P}/composants/ouvertures/{i}/sortie/networkpolicy.yaml", ENT + dump(sortie)); w(f"{P}/composants/ouvertures/{i}/sortie/kustomization.yaml", KZ)
        if app:
            par_app[app].append(f"../ouvertures/{i}/sortie")
        else:
            cote[zsrc].append(f"../ouvertures/{i}/sortie")
            if zdst in (None, zsrc):
                intra[zsrc].append(f"../ouvertures/{i}/sortie")
    if zdst is not None:
        entree = {"apiVersion": "networking.k8s.io/v1", "kind": "NetworkPolicy",
                  "metadata": {"name": i + "-entree", "namespace": pods[vers]["espace"], "annotations": ann},
                  "spec": {"podSelector": {"matchLabels": pods[vers]["etiquettes"]}, "policyTypes": ["Ingress"],
                           "ingress": [{"from": [regle_src], "ports": ports}]}}
        w(f"{P}/composants/ouvertures/{i}/entree/networkpolicy.yaml", ENT + dump(entree)); w(f"{P}/composants/ouvertures/{i}/entree/kustomization.yaml", KZ)
        if app:
            par_app[app].append(f"../ouvertures/{i}/entree")
        else:
            cote[zdst].append(f"../ouvertures/{i}/entree")
            if zsrc in (None, zdst):  # flux interne à la zone, venu du poste ou d'un espace technique
                intra[zdst].append(f"../ouvertures/{i}/entree")
for z in zones:
    for nom, lst, quoi in ((f"ouvertures-zone-{z}", cote[z], "grappe partagée : chaque flux touchant la zone, des deux côtés"),
                           (f"ouvertures-intra-zone-{z}", intra[z], "zones éclatées et fédération : seuls les flux internes à la zone, ceux du poste, des espaces techniques et vers l'API ; les flux entre zones ne sont pas rendus (arrêt A-3)")):
        w(f"{P}/composants/{nom}/kustomization.yaml",
          f"# Ouvertures de la zone {z}, {quoi}.\napiVersion: kustomize.config.k8s.io/v1alpha1\nkind: Component\n" +
          (dump({"resources": sorted(lst)}) if lst else "resources: []\n"))
# Applications : leurs ouvertures en un composant, et une instance par environnement × substrat, de
# la même forme que celles des zones (même substrats, même plafond du poste, mêmes étiquettes).
for a in apps:
    w(f"{P}/composants/ouvertures-application-{a}/kustomization.yaml",
      f"# Ouvertures de l'application {a} : chaque flux qui la touche, des deux côtés (story D.1).\n"
      "apiVersion: kustomize.config.k8s.io/v1alpha1\nkind: Component\n" +
      (dump({"resources": sorted(par_app[a])}) if par_app[a] else "resources: []\n"))
substrats = sorted(os.listdir(f"{P}/substrats"))
for env in sorted(os.listdir(f"{P}/environnements")):
    for sub in substrats:
        for a in apps:
            composants = [f"../../../../composants/ouvertures-application-{a}"]
            if sub == "poste-k3d":
                composants.append("../../../../composants/plafond-poste")
            w(f"{P}/environnements/{env}/{sub}/application-{a}/kustomization.yaml",
              f"# Instance {sub} × {env} de l'application {a} (story D.1) : son espace, son refus par défaut,\n"
              f"# son DNS, son plafond et ses ouvertures. Générée par generer-ouvertures.py.\n" +
              dump({"apiVersion": "kustomize.config.k8s.io/v1beta1", "kind": "Kustomization",
                    "resources": [f"../../../../applications/{a}"], "components": composants,
                    "labels": [{"pairs": {"kongruenz.coop/environnement": env, "kongruenz.coop/substrat": sub}}]}))
