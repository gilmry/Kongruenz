#!/usr/bin/env python3
"""Secrets de TEST des applications d'essai (story D.1), tirés au hasard, jamais versionnés.

Usage : secrets-applications.py <dossier clair> <application>...
Écrit un Secret par fichier dans <dossier clair>/<application>/ (droits 600) ; la livraison
(harness/livrer-applications.sh) les chiffre aussitôt par SOPS vers la clé age de test de la zone de
l'application, vérifie qu'aucune valeur n'y reste en clair, puis efface le dossier clair. Rien n'est
affiché. La base de chaque application n'est pas ici : CNPG écrit son Secret `<application>-pg-app`.

Taginy : `taginy-secrets` (JWT_SECRET, ADMIN_PASSWORD, refusés par Taginy s'ils manquent) et
`taginy-s3`, la clé de son bucket Garage dédié, née ici, hors de Garage, au format de Garage (comme
les clés de la story 4.4, poste-k3d/secrets-dev.py), importée ensuite par l'API d'administration.
Carnet : `carnet-secrets`, les quatre clés que génère son docker/demarrer.sh.
"""
import os
import secrets
import sys

import yaml


def cle_garage():
    """Clé d'accès au format de Garage : identifiant GK + 24 hexadécimaux, secret de 64."""
    return "GK" + secrets.token_hex(12), secrets.token_hex(32)


def tirer(app):
    if app == "taginy":
        cle = cle_garage()
        return {
            "taginy-secrets": {"JWT_SECRET": secrets.token_urlsafe(48), "ADMIN_PASSWORD": secrets.token_urlsafe(24)},
            "taginy-s3": {"ACCESS_KEY_ID": cle[0], "ACCESS_SECRET_KEY": cle[1]},
        }
    if app == "carnet":
        return {"carnet-secrets": {k: secrets.token_hex(32) for k in (
            "RMM_CLE_CHIFFREMENT", "RMM_SUPERVISEUR_JETON", "RMM_PAIEMENT_CLE_SIGNATURE", "RMM_CONSTRUCTEUR_JETON")}}
    raise SystemExit(f"application inconnue : {app}")


def main(dossier, apps):
    os.umask(0o077)
    for app in apps:
        os.makedirs(os.path.join(dossier, app), mode=0o700, exist_ok=True)
        for nom, valeurs in tirer(app).items():
            doc = {"apiVersion": "v1", "kind": "Secret", "type": "Opaque",
                   "metadata": {"name": nom, "namespace": app,
                                "labels": {"kongruenz.coop/secret-de-test": "oui"}},
                   "stringData": valeurs}
            with open(os.path.join(dossier, app, f"{nom}.yaml"), "w", encoding="utf-8") as f:
                yaml.safe_dump(doc, f, sort_keys=False)


if __name__ == "__main__":
    if len(sys.argv) < 3:
        print(__doc__, file=sys.stderr)
        sys.exit(2)
    main(sys.argv[1], sys.argv[2:])
