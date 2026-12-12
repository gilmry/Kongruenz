#!/usr/bin/env python3
"""Secrets d'amorçage de dev (story 4.3), tirés au hasard à chaque levée, jamais versionnés.

Usage : secrets-dev.py <dossier clair> <empreintes.txt>
Écrit un Secret par fichier dans <dossier clair>/zone-N/ (droits 600) ; le gate `terrain` les chiffre
aussitôt par SOPS vers la clé age de test de leur zone (un destinataire par zone, Sluis ADR-043 § 5),
puis efface le clair. <empreintes.txt> reçoit, pour
chaque valeur, « espace secret clé sha256 » : le gate prouve que Flux a déchiffré sans garder la
valeur. Valeurs fictives de dev : aucune n'a de sens hors de la grappe jetable."""
import hashlib
import os
import secrets
import sys

import yaml

def tirer():
    return {
        (2, "confiance", "keycloak-admin-amorce"): {"username": "admin-amorce", "password": secrets.token_urlsafe(24)},
        (2, "confiance", "royaume-essai"): {"mot-de-passe-personne-1": secrets.token_urlsafe(24),
                                            "mot-de-passe-personne-2": secrets.token_urlsafe(24),
                                            "secret-agent": secrets.token_urlsafe(24)},
    }


def main(dossier, empreintes):
    lignes = []
    for (zone, ns, nom), valeurs in tirer().items():
        os.makedirs(os.path.join(dossier, f"zone-{zone}"), mode=0o700, exist_ok=True)
        doc = {"apiVersion": "v1", "kind": "Secret", "metadata": {"name": nom, "namespace": ns},
               "type": "Opaque", "stringData": valeurs}
        chemin = os.path.join(dossier, f"zone-{zone}", f"{nom}.yaml")
        fd = os.open(chemin, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            yaml.safe_dump(doc, f, sort_keys=False)
        lignes += [f"{ns} {nom} {k} {hashlib.sha256(v.encode()).hexdigest()}" for k, v in valeurs.items()]
    with open(empreintes, "w", encoding="utf-8") as f:
        f.write("\n".join(lignes) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2]))
