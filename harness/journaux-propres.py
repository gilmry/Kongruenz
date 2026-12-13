#!/usr/bin/env python3
"""Ni secret ni donnée personnelle dans les journaux et les métriques (story 4.7, FR-034, DoD 8).

Usage : journaux-propres.py <dossier>
  <dossier>        les journaux et métriques relevés (un fichier par source, `*.log`).
  KZ_AIGUILLES     fichier (mode 600) des valeurs cherchées, une par ligne : « étiquette<TAB>valeur ».
                   Valeurs des Secrets de la grappe, jetons émis pendant le parcours, données
                   personnelles fictives semées dans le royaume, marqueur envoyé dans une charge.

Rouge (1) si une valeur, ou une forme de secret reconnue (jeton JWT, jeton OpenBao, clé age ou
privée, adresse avec mot de passe), apparaît dans un fichier ; rouge (2) si rien n'a été relevé ou si
aucune valeur n'est cherchée (preuve vide). Ne montre jamais une valeur : le fichier et l'étiquette.
"""
import os
import re
import sys
from pathlib import Path

# Formes reconnues sans connaître la valeur. Une valeur courte (< 8) n'est pas cherchée : elle
# rougirait sur du texte ordinaire sans rien prouver.
FORMES = {
    "jeton JWT": re.compile(r"eyJ[A-Za-z0-9_-]{8,}\.eyJ[A-Za-z0-9_-]{8,}"),
    "jeton OpenBao": re.compile(r"\b(?:hvs|hvb|hvr)\.[A-Za-z0-9_-]{20,}"),
    "clé age": re.compile(r"AGE-SECRET-KEY-1[0-9A-Z]{20,}"),
    "clé privée": re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----"),
    "adresse avec mot de passe": re.compile(r"[a-z][a-z0-9+.-]*://[^/\s:@]+:[^@\s/]{4,}@"),
}
LONGUEUR_MIN = 8


def lire_aiguilles(chemin):
    aiguilles = []
    for ligne in Path(chemin).read_text(encoding="utf-8").splitlines():
        etiquette, _, valeur = ligne.partition("\t")
        if len(valeur) >= LONGUEUR_MIN:
            aiguilles.append((etiquette, valeur))
    return aiguilles


def main(argv):
    if len(argv) != 1 or "KZ_AIGUILLES" not in os.environ:
        print(__doc__)
        return 2
    fichiers = sorted(p for p in Path(argv[0]).glob("*.log") if p.is_file())
    aiguilles = lire_aiguilles(os.environ["KZ_AIGUILLES"])
    if not fichiers or not aiguilles:
        print(f"journaux: 🔴 preuve vide ({len(fichiers)} journal(aux), {len(aiguilles)} valeur(s) cherchée(s))")
        return 2
    trouve = 0
    octets = 0
    for f in fichiers:
        texte = f.read_text(encoding="utf-8", errors="replace")
        octets += len(texte)
        vus = sorted({e for e, v in aiguilles if v in texte} | {n for n, r in FORMES.items() if r.search(texte)})
        for e in vus:
            print(f"journaux: 🔴 {f.name} : {e}")
        trouve += len(vus)
    if trouve:
        print(f"journaux: 🔴 {trouve} présence(s) ; valeurs jamais affichées")
        return 1
    print(f"journaux: 🟢 {len(fichiers)} journal(aux) ({octets} octets), {len(aiguilles)} valeur(s) "
          f"et {len(FORMES)} forme(s) cherchées, aucune trouvée")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
