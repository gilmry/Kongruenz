#!/usr/bin/env bash
# Gate `a-confirmer` (story T.2, DoD 9) : l'inventaire docs/pilotage/a-confirmer.md suit le dépôt.
#   rouge si un marquage « à confirmer » du dépôt (toute casse, espace insécable ou fin de ligne
#         entre les deux mots, « a » sans accent compris) n'est couvert par aucune ligne ;
#   rouge si une ligne cite un fichier qui n'existe plus, ou un repère qui n'est plus à côté d'un
#         marquage (le point a été levé ou déplacé : mettre l'inventaire à jour) ;
#   rouge si l'état d'une ligne n'est pas l'un des états admis.
# Une ligne de l'inventaire : | n | `fichier` | `repère` | affirmation | état | source | qui |
# Le repère est un extrait exact de la ligne du marquage ; il couvre alors les seuls marquages de
# cette ligne. À défaut (prose coupée), il est pris sur la ligne précédente ou suivante. Seuls
# l'inventaire et ce script sont exclus du relevé. Fichiers suivis par git (ou arbre sans target/).
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
python3 - "$KZ_RACINE" <<'PY'
import os, re, subprocess, sys
racine = sys.argv[1]
INVENTAIRE = "docs/pilotage/a-confirmer.md"
EXCLUS = {INVENTAIRE, "harness/run-a-confirmer.sh"}
ETATS = ("confirmé", "toujours marqué", "tranché par le PO", "règle")
MARQUE = re.compile(r"(?<![^\W\d_])[aàAÀ][\s ]+confirmer", re.I)
norm = lambda s: " ".join(s.replace(" ", " ").split())

try:
    fichiers = subprocess.run(["git", "-C", racine, "ls-files", "--cached", "--others", "--exclude-standard"],
                              capture_output=True, text=True, check=True).stdout.splitlines()
except (OSError, subprocess.CalledProcessError):  # hors git : l'arbre, sans les sorties
    fichiers = []
    for d, ds, fs in os.walk(racine):
        ds[:] = [x for x in ds if x not in ("target", ".git", "rapports")]
        fichiers += [os.path.relpath(os.path.join(d, f), racine) for f in fs]

marques = []  # (fichier, n° de ligne, ligne normalisée, fenêtre normalisée)
for f in sorted(fichiers):
    if f in EXCLUS or f.startswith("target/"):
        continue
    try:
        texte = open(os.path.join(racine, f), encoding="utf-8").read()
    except (OSError, UnicodeDecodeError):
        continue
    lignes = texte.split("\n")
    for m in MARQUE.finditer(texte):
        n = texte.count("\n", 0, m.start())
        marques.append((f, n + 1, norm(lignes[n]), norm(" ".join(lignes[max(0, n - 1):n + 2]))))

erreurs = []
chemin = os.path.join(racine, INVENTAIRE)
if not os.path.isfile(chemin):
    print(f"a-confirmer: 🔴 inventaire absent ({INVENTAIRE}) pour {len(marques)} marquage(s)")
    sys.exit(1)
LIGNE = re.compile(r"^\|\s*(\d+)\s*\|\s*`([^`]+)`\s*\|\s*`([^`]+)`\s*\|(.*)$")
entrees = []
for i, l in enumerate(open(chemin, encoding="utf-8").read().split("\n"), 1):
    m = LIGNE.match(l)
    if not m:
        continue
    cellules = [c.strip() for c in m.group(4).split("|")]
    num, fichier, repere = m.group(1), m.group(2), norm(m.group(3))
    if len(cellules) < 4:
        erreurs.append(f"inventaire l.{i} (n°{num}) : colonnes manquantes")
        continue
    etat = cellules[1]
    if not any(etat.lower().startswith(e.lower()) for e in ETATS):
        erreurs.append(f"inventaire l.{i} (n°{num}) : état « {etat} » hors de : {', '.join(ETATS)}")
    if not os.path.isfile(os.path.join(racine, fichier)):
        erreurs.append(f"inventaire n°{num} : `{fichier}` n'existe plus")
        continue
    entrees.append((num, fichier, repere))

couvertes = set()
for num, fichier, repere in entrees:
    # Repère sur la ligne même du marquage : il ne couvre que les marquages de cette ligne. Sinon
    # (prose coupée), la ligne précédente ou suivante.
    vues = [k for k, (f, _, ligne, _) in enumerate(marques) if f == fichier and repere in ligne] \
        or [k for k, (f, _, _, fen) in enumerate(marques) if f == fichier and repere in fen]
    if not vues:
        erreurs.append(f"inventaire n°{num} : repère « {repere} » plus près d'aucun marquage de `{fichier}`")
    couvertes.update(vues)
for k, (f, n, _, _) in enumerate(marques):
    if k not in couvertes:
        erreurs.append(f"{f}:{n} : marquage absent de l'inventaire")
if erreurs:
    print("a-confirmer: 🔴", *erreurs, sep="\n  ")
    sys.exit(1)
print(f"a-confirmer: 🟢 {len(marques)} marquage(s) du dépôt, tous à l'inventaire ({len(entrees)} ligne(s), aucune périmée)")
PY
