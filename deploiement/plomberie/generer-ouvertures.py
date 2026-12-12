#!/usr/bin/env python3
"""Génère composants/ouvertures*/ depuis flux.yaml (une politique nommée par côté de flux).

Usage : python3 deploiement/plomberie/generer-ouvertures.py <racine du dépôt>. Les fichiers produits
sont des sources versionnées ; le gate `rendu` ne fait pas confiance à ce script : il compare le
rendu Kustomize à la déclaration avec son propre code (deploiement/tests/verifier_rendu.py)."""
import yaml, os, sys
R = sys.argv[1]; P = f"{R}/deploiement/plomberie"
d = yaml.safe_load(open(f"{P}/flux.yaml"))
esp, pods, flux = d["espaces"], d["pods"], d["flux"]
def w(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True); open(path, "w").write(text)
def dump(o): return yaml.safe_dump(o, sort_keys=False, allow_unicode=True, default_flow_style=False)
ENT = "# Ouverture nommée d'après la matrice de l'architecture § 8, déclarée dans plomberie/flux.yaml.\n"
KZ = "apiVersion: kustomize.config.k8s.io/v1beta1\nkind: Kustomization\nresources:\n- networkpolicy.yaml\n"
zones = sorted({v["zone"] for v in esp.values()})
cote = {z: [] for z in zones}; intra = {z: [] for z in zones}
for f in flux:
    i = f["id"]; v = pods[f["vers"]]; ports = [{"protocol": p["protocole"], "port": p["port"]} for p in f["ports"]]
    ann = {"kongruenz.coop/flux": i, "kongruenz.coop/matrice": f["matrice"]}
    if "origine" in f["de"]:
        src_rule = {"ipBlock": {"cidr": d["origines"][f["de"]["origine"]]["cidr"]}}; zsrc = None
    else:
        s = pods[f["de"]]; zsrc = esp[s["espace"]]["zone"]
        src_rule = {"namespaceSelector": {"matchLabels": {"kubernetes.io/metadata.name": s["espace"]}},
                    "podSelector": {"matchLabels": s["etiquettes"]}}
        sortie = {"apiVersion": "networking.k8s.io/v1", "kind": "NetworkPolicy",
                  "metadata": {"name": i + "-sortie", "namespace": s["espace"], "annotations": ann},
                  "spec": {"podSelector": {"matchLabels": s["etiquettes"]}, "policyTypes": ["Egress"],
                           "egress": [{"to": [{"namespaceSelector": {"matchLabels": {"kubernetes.io/metadata.name": v["espace"]}},
                                               "podSelector": {"matchLabels": v["etiquettes"]}}], "ports": ports}]}}
        w(f"{P}/composants/ouvertures/{i}/sortie/networkpolicy.yaml", ENT + dump(sortie)); w(f"{P}/composants/ouvertures/{i}/sortie/kustomization.yaml", KZ)
        cote[zsrc].append(f"../ouvertures/{i}/sortie")
    zdst = esp[v["espace"]]["zone"]
    entree = {"apiVersion": "networking.k8s.io/v1", "kind": "NetworkPolicy",
              "metadata": {"name": i + "-entree", "namespace": v["espace"], "annotations": ann},
              "spec": {"podSelector": {"matchLabels": v["etiquettes"]}, "policyTypes": ["Ingress"],
                       "ingress": [{"from": [src_rule], "ports": ports}]}}
    w(f"{P}/composants/ouvertures/{i}/entree/networkpolicy.yaml", ENT + dump(entree)); w(f"{P}/composants/ouvertures/{i}/entree/kustomization.yaml", KZ)
    cote[zdst].append(f"../ouvertures/{i}/entree")
    if zsrc in (None, zdst):  # flux interne à la zone (ou venu du poste) : rendable sur grappes éclatées
        intra[zdst].append(f"../ouvertures/{i}/entree")
        if zsrc is not None: intra[zdst].append(f"../ouvertures/{i}/sortie")
for z in zones:
    for nom, lst, quoi in ((f"ouvertures-zone-{z}", cote[z], "grappe partagée : chaque flux touchant la zone, des deux côtés"),
                           (f"ouvertures-intra-zone-{z}", intra[z], "zones éclatées et fédération : seuls les flux internes à la zone et ceux du poste ; les flux entre zones ne sont pas rendus (arrêt A-3)")):
        w(f"{P}/composants/{nom}/kustomization.yaml",
          f"# Ouvertures de la zone {z}, {quoi}.\napiVersion: kustomize.config.k8s.io/v1alpha1\nkind: Component\n" +
          (dump({"resources": sorted(lst)}) if lst else "resources: []\n"))
