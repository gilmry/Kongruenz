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
def zone_de(pod): return esp[pods[pod]["espace"]]["zone"] if pods[pod]["espace"] in esp else None
def selecteur(pod):
    return {"namespaceSelector": {"matchLabels": {"kubernetes.io/metadata.name": pods[pod]["espace"]}},
            "podSelector": {"matchLabels": pods[pod]["etiquettes"]}}
for f in flux:
    i = f["id"]; ports = [{"protocol": p["protocole"], "port": p["port"]} for p in f["ports"]]
    ann = {"kongruenz.coop/flux": i, "kongruenz.coop/matrice": f["matrice"]}
    de, vers = f["de"], f["vers"]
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
        cote[zsrc].append(f"../ouvertures/{i}/sortie")
        if zdst in (None, zsrc):
            intra[zsrc].append(f"../ouvertures/{i}/sortie")
    if zdst is not None:
        entree = {"apiVersion": "networking.k8s.io/v1", "kind": "NetworkPolicy",
                  "metadata": {"name": i + "-entree", "namespace": pods[vers]["espace"], "annotations": ann},
                  "spec": {"podSelector": {"matchLabels": pods[vers]["etiquettes"]}, "policyTypes": ["Ingress"],
                           "ingress": [{"from": [regle_src], "ports": ports}]}}
        w(f"{P}/composants/ouvertures/{i}/entree/networkpolicy.yaml", ENT + dump(entree)); w(f"{P}/composants/ouvertures/{i}/entree/kustomization.yaml", KZ)
        cote[zdst].append(f"../ouvertures/{i}/entree")
        if zsrc in (None, zdst):  # flux interne à la zone, venu du poste ou d'un espace technique
            intra[zdst].append(f"../ouvertures/{i}/entree")
for z in zones:
    for nom, lst, quoi in ((f"ouvertures-zone-{z}", cote[z], "grappe partagée : chaque flux touchant la zone, des deux côtés"),
                           (f"ouvertures-intra-zone-{z}", intra[z], "zones éclatées et fédération : seuls les flux internes à la zone, ceux du poste, des espaces techniques et vers l'API ; les flux entre zones ne sont pas rendus (arrêt A-3)")):
        w(f"{P}/composants/{nom}/kustomization.yaml",
          f"# Ouvertures de la zone {z}, {quoi}.\napiVersion: kustomize.config.k8s.io/v1alpha1\nkind: Component\n" +
          (dump({"resources": sorted(lst)}) if lst else "resources: []\n"))
