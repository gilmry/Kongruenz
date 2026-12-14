#!/usr/bin/env python3
"""Secrets d'amorçage de dev (stories 4.3 et 4.4), tirés au hasard à chaque levée, jamais versionnés.

Usage : secrets-dev.py <dossier clair> <empreintes.txt>
Écrit un Secret par fichier dans <dossier clair>/zone-N/ (droits 600) ; le gate `terrain` les chiffre
aussitôt par SOPS vers la clé age de test de leur zone (un destinataire par zone, Sluis ADR-043 § 5),
puis efface le clair. <empreintes.txt> reçoit, pour
chaque valeur, « espace secret clé sha256 » : le gate prouve que Flux a déchiffré sans garder la
valeur. Valeurs fictives de dev : aucune n'a de sens hors de la grappe jetable."""
import hashlib
import json
import os
import secrets
import sys

import yaml

def cle_garage():
    """Clé d'accès au format de Garage : identifiant GK + 24 hexadécimaux, secret de 64."""
    return "GK" + secrets.token_hex(12), secrets.token_hex(32)


# Type de Secret quand il n'est pas `Opaque` (CNPG exige `basic-auth` pour l'amorce du propriétaire).
TYPES = {"os-pg-proprietaire": "kubernetes.io/basic-auth", "os-pg-applicatif": "kubernetes.io/basic-auth"}


def cles_sauvegardes():
    """Identifiants des deux buckets du Garage de sauvegarde (story 4.6, ADR-020) : tirés une fois
    dans le kit de reprise, lus ici (KZ_CLES_SAUVEGARDES, fichier en clair du dossier temporaire du
    harnais), jamais retirés à la levée ; sinon tirés comme les autres (essais hors harnais)."""
    chemin = os.environ.get("KZ_CLES_SAUVEGARDES")
    if not chemin:
        return cle_garage(), cle_garage()
    with open(chemin, encoding="utf-8") as f:
        k = json.load(f)
    return tuple(k["archives-base"]), tuple(k["sauvegardes-confiance"])


def tirer():
    fichiers, preuves = cle_garage(), cle_garage()
    archives, sauvegardes = cles_sauvegardes()
    # Propriétaire de la base de l'OS (story 4.5) : CNPG crée le rôle avec ce mot de passe, l'OS
    # reçoit l'adresse de la base dans son propre espace (`os`), jamais le secret de `donnees`.
    mdp_os = secrets.token_hex(24)
    # Rôle applicatif de la base (story 4.5b) : CNPG le crée (rôle géré) avec ce mot de passe ; l'OS
    # ne reçoit que lui (SELECT et INSERT), jamais l'adresse du propriétaire.
    mdp_app = secrets.token_hex(24)
    return {
        (2, "confiance", "keycloak-admin-amorce"): {"username": "admin-amorce", "password": secrets.token_urlsafe(24)},
        (2, "confiance", "royaume-essai"): {"mot-de-passe-personne-1": secrets.token_urlsafe(24),
                                            "mot-de-passe-personne-2": secrets.token_urlsafe(24),
                                            "secret-agent": secrets.token_urlsafe(24)},
        # Story L.3 : jetons machine du déploiement consenti (agent demandeur, exécutant), dans un
        # Secret neuf : une grappe déjà livrée le reçoit sans qu'aucune valeur existante change.
        (2, "confiance", "royaume-deploiement"): {"secret-agent-demandeur": secrets.token_urlsafe(24),
                                                  "secret-executant": secrets.token_urlsafe(24)},
        # Sauvegardes de la confiance (instantanés d'OpenBao) : identifiants de la zone 2.
        (2, "confiance", "garage-sauvegardes-confiance"): {"ACCESS_KEY_ID": sauvegardes[0], "ACCESS_SECRET_KEY": sauvegardes[1]},
        (1, "donnees", "garage-admin"): {"jeton": secrets.token_urlsafe(32)},
        # Secret RPC entre nœuds de Garage : 32 octets en hexadécimal (format attendu par Garage).
        (1, "donnees", "garage-rpc"): {"rpcSecret": secrets.token_hex(32)},
        # Archive de la base de l'OS : identifiants propres au bucket `archives-base`.
        (1, "donnees", "os-pg-archive"): {"ACCESS_KEY_ID": archives[0], "ACCESS_SECRET_KEY": archives[1], "REGION": "garage"},
        # Fichiers et preuves : consommés par l'OS (story 4.5) ; la copie du dernier hachage de la
        # chaîne d'audit va dans `preuves` (écriture côté noyau à venir).
        (1, "donnees", "garage-fichiers"): {"ACCESS_KEY_ID": fichiers[0], "ACCESS_SECRET_KEY": fichiers[1]},
        (1, "donnees", "garage-preuves"): {"ACCESS_KEY_ID": preuves[0], "ACCESS_SECRET_KEY": preuves[1]},
        (1, "donnees", "os-pg-proprietaire"): {"username": "kongruenz", "password": mdp_os},
        (1, "donnees", "os-pg-applicatif"): {"username": "kongruenz_app", "password": mdp_app},
        (1, "os", "os-associe-applicatif"): {
            "uri": f"postgresql://kongruenz_app:{mdp_app}@os-pg-rw.donnees.svc.cluster.local:5432/kongruenz"},
        # Jeton d'OpenBao de l'OS (story 4.5b) : identifiant tiré ici, le harnais crée le jeton sous cet
        # identifiant avec la seule politique `os-signature` (OpenBao refuse un « . » dans un
        # identifiant choisi).
        (1, "os", "os-associe-openbao"): {"jeton": secrets.token_hex(24)},
    }


def main(dossier, empreintes):
    lignes = []
    for (zone, ns, nom), valeurs in tirer().items():
        os.makedirs(os.path.join(dossier, f"zone-{zone}"), mode=0o700, exist_ok=True)
        doc = {"apiVersion": "v1", "kind": "Secret", "metadata": {"name": nom, "namespace": ns},
               "type": TYPES.get(nom, "Opaque"), "stringData": valeurs}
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
