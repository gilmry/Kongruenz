#!/usr/bin/env python3
"""Gate `mutants` : mutants déclarés, tirés d'une exigence écrite (SEC-xxx) ou d'une règle suivie.

Portage Rust du gate de Foyer (skills/ADR-mutants-declares.md). Le catalogue
(`tests/mutants/catalogue.toml`) est écrit par les gardiens, pas généré en masse. Chaque mutant
casse une règle précise ; le gate l'applique sur une COPIE du dépôt, jamais dans l'arbre de
travail, et rejoue les tests qu'il désigne (`tests = ["crate"]` ou `["crate::filtre"]`). Une règle
du harnais (bash, Python) se juge par `tests = ["script:harness/<script>"]` : le script est joué dans
la copie, rouge s'il sort en erreur ; il compte ses cas par des lignes « ✓ » (aucune : sélection vide).

- `attendu = "tué"` (par défaut) : un test doit rougir ;
- `attendu = "survivant"` avec `story = "TE-xx"` : trou de preuve connu, suivi par une story.

Rouge quand la réalité diffère de la déclaration (cliquet), sur un mutant orphelin, une sélection
invalide (non verte sur le code intact, vide), un mutant qui ne compile pas, un catalogue mal formé.
La copie vit à un chemin stable (`target/mutants/depot`), la compilation est incrémentale.

Codes : 0 vert ; 1 verdict contraire ; 2 orphelin ; 3 sélection ou mutant invalide ; 4 catalogue
mal formé. Bibliothèque standard seulement (tomllib, Python 3.11+).
"""
from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import time
import tomllib
from pathlib import Path

# Story E0.1 (décision du PO du 2026-12-20, C-1) : les identifiants du PRD de l'OS d'entité,
# FR-E<nn> et NFR-E<nn>, tels quels ; rien d'autre (harness/autotest-protege.sh).
PROTEGE = re.compile(r"^(SEC-\d{3}|R-[\w.-]+|FR-\d+[\w.-]*|FR-E\d{2}|NFR-E\d{2}|ADR-\d+|DoD-\d)$")
# Familles numérotées dans un document (PRD, architecture, ADR) : l'exigence citée doit y exister
# (TE-E01). R-… et DoD-n n'y sont pas : une règle R-… s'énonce souvent au seul catalogue, et la
# lettre de mission nomme ses critères autrement que « DoD-n ».
DOCUMENTEE = re.compile(r"^(SEC|N?FR|ADR)-")
IDENT = re.compile(r"^M-[\w.-]+$")
SELECTION = re.compile(r"^([A-Za-z0-9_-]+(::[A-Za-z0-9_:]+)?|script:harness/[\w.-]+\.(sh|py))$")
CAS_VERT = re.compile(r"^\s*✓", re.M)
MAX_PAR_EXIGENCE = 5


def exigence_absente(exigence: str, documents: str) -> bool:
    """Vrai si une exigence numérotée n'est nommée, mot entier, dans aucun document."""
    return bool(DOCUMENTEE.match(exigence)
                and not re.search(rf"(?<![\w-]){re.escape(exigence)}(?![\w-])", documents))


def lire_catalogue(chemin: Path, racine: Path) -> tuple[list[dict], list[str]]:
    erreurs: list[str] = []
    if not chemin.exists():
        return [], []
    try:
        donnees = tomllib.loads(chemin.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as e:
        return [], [f"catalogue illisible : {e}"]
    mutants = donnees.get("mutant", [])
    vus: set[str] = set()
    par_exigence: dict[str, int] = {}
    documents = "\n".join(f.read_text(encoding="utf-8") for f in sorted((racine / "docs").rglob("*.md")))
    for i, m in enumerate(mutants):
        ou = f"mutant n°{i + 1} ({m.get('id', '?')})"
        manque = [c for c in ("id", "protege", "fichier", "avant", "apres", "tests") if c not in m]
        if manque:
            erreurs.append(f"{ou} : clé(s) absente(s) : {', '.join(manque)}")
            continue
        if not IDENT.match(m["id"]):
            erreurs.append(f"{ou} : identifiant hors forme M-…")
        if m["id"] in vus:
            erreurs.append(f"{ou} : identifiant en double")
        vus.add(m["id"])
        if not PROTEGE.fullmatch(m["protege"]):
            erreurs.append(f"{ou} : `protege` nomme SEC-xxx, R-…, FR-…, FR-E<nn>, NFR-E<nn>, ADR-… ou DoD-n")
        elif exigence_absente(m["protege"], documents):
            erreurs.append(f"{ou} : `protege` nomme {m['protege']}, absente de docs/**/*.md")
        par_exigence[m["protege"]] = par_exigence.get(m["protege"], 0) + 1
        if m["avant"] == m["apres"]:
            erreurs.append(f"{ou} : `avant` et `apres` identiques")
        if (not isinstance(m["tests"], list) or not m["tests"]
                or not all(isinstance(t, str) and SELECTION.match(t) for t in m["tests"])):
            erreurs.append(f"{ou} : `tests` est une liste non vide de « crate », « crate::filtre » "
                           "ou « script:harness/<script> »")
        elif any(t.startswith("script:") and not (racine / t[len("script:"):]).is_file() for t in m["tests"]):
            erreurs.append(f"{ou} : script de `tests` introuvable dans le dépôt")
        attendu = m.get("attendu", "tué")
        if attendu not in ("tué", "survivant"):
            erreurs.append(f"{ou} : `attendu` vaut « tué » ou « survivant »")
        if attendu == "survivant" and not re.match(r"^(TE|S)-[\w.]+$", m.get("story", "")):
            erreurs.append(f"{ou} : un survivant déclaré nomme sa story (`story = \"TE-xx\"`)")
        f = (racine / m["fichier"]).resolve()
        if not str(f).startswith(str(racine.resolve()) + os.sep) or not f.is_file():
            erreurs.append(f"{ou} : fichier introuvable dans le dépôt : {m['fichier']}")
    for exigence, n in sorted(par_exigence.items()):
        if n > MAX_PAR_EXIGENCE:
            erreurs.append(f"{exigence} : {n} mutants, {MAX_PAR_EXIGENCE} au plus (catalogue contrôlé)")
    return mutants, erreurs


def fichiers_changes(racine: Path, base: str) -> set[str]:
    sortie = subprocess.run(["git", "-C", str(racine), "diff", "--name-only", base, "--"],
                            capture_output=True, text=True, check=True).stdout
    suivis = subprocess.run(["git", "-C", str(racine), "ls-files", "--others", "--exclude-standard"],
                            capture_output=True, text=True, check=True).stdout
    return {l for l in (sortie + suivis).splitlines() if l}


def commande(selection: str) -> list[str]:
    crate, _, filtre = selection.partition("::")
    return ["-p", crate] + (["--", filtre] if filtre else [])


def jouer(copie: Path, cible: Path, selections: list[str], delai: int) -> tuple[str, int, float]:
    """Rend (issue, nombre de tests joués, durée) ; issue ∈ vert, rouge, compile, delai."""
    env = dict(os.environ, CARGO_TARGET_DIR=str(cible))
    debut = time.monotonic()
    joues = 0
    for sel in selections:
        if sel.startswith("script:"):
            script = sel[len("script:"):]
            try:
                t = subprocess.run(["python3" if script.endswith(".py") else "bash", script], cwd=copie,
                                   env=dict(env, KZ_RACINE=str(copie)), capture_output=True, text=True,
                                   timeout=delai)
            except subprocess.TimeoutExpired:
                return "delai", joues, time.monotonic() - debut
            joues += len(CAS_VERT.findall(t.stdout))
            if t.returncode != 0:
                return "rouge", joues, time.monotonic() - debut
            continue
        crate = sel.partition("::")[0]
        try:
            b = subprocess.run(["cargo", "test", "--quiet", "--no-run", "-p", crate], cwd=copie, env=env,
                               capture_output=True, text=True, timeout=delai)
            if b.returncode != 0:
                return "compile", joues, time.monotonic() - debut
            t = subprocess.run(["cargo", "test", "--quiet", *commande(sel)], cwd=copie, env=env,
                               capture_output=True, text=True, timeout=delai)
        except subprocess.TimeoutExpired:
            return "delai", joues, time.monotonic() - debut
        joues += sum(int(n) for n in re.findall(r"running (\d+) tests?", t.stdout))
        if t.returncode != 0:
            return "rouge", joues, time.monotonic() - debut
    return "vert", joues, time.monotonic() - debut


def copier(racine: Path, copie: Path) -> None:
    copie.mkdir(parents=True, exist_ok=True)
    # Sans garder les dates : un fichier rétabli doit paraître plus récent que la compilation du
    # mutant précédent, sinon cargo croit sa cible à jour et rejoue le mutant.
    subprocess.run(["rsync", "-rlp", "--checksum", "--delete", "--exclude", "/target/", "--exclude", "/.git/",
                    "--exclude", "/harness/rapports/", f"{racine}/", f"{copie}/"], check=True)


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--racine", default=str(Path(__file__).resolve().parent.parent))
    p.add_argument("--catalogue", default="tests/mutants/catalogue.toml")
    p.add_argument("--travail", help="dossier de la copie et de sa cible (défaut : <racine>/target/mutants)")
    p.add_argument("--base", help="ne jouer que les mutants dont le fichier a changé depuis ce commit")
    p.add_argument("--delai", type=int, default=900, help="secondes par commande cargo")
    p.add_argument("--rapport", default="harness/rapports/mutants")
    a = p.parse_args()

    racine = Path(a.racine).resolve()
    mutants, erreurs = lire_catalogue(racine / a.catalogue, racine)
    if erreurs:
        print("mutants : 🔴 catalogue mal formé", *erreurs, sep="\n  ")
        return 4
    if a.base:
        changes = fichiers_changes(racine, a.base)
        mutants = [m for m in mutants if m["fichier"] in changes or a.catalogue in changes]
    if not mutants:
        print("mutants : 🟢 aucun mutant à jouer" + (f" (rien n'a changé depuis {a.base})" if a.base else ""))
        return 0

    travail = Path(a.travail).resolve() if a.travail else racine / "target" / "mutants"
    copie, cible = travail / "depot", travail / "cible"
    copier(racine, copie)
    resultats: list[dict] = []
    pire = 0
    base: dict[tuple, tuple[str, int]] = {}
    for sel in {tuple(m["tests"]) for m in mutants}:
        issue, joues, _ = jouer(copie, cible, list(sel), a.delai)
        base[sel] = (issue, joues)
    for m in mutants:
        r = {"id": m["id"], "protege": m["protege"], "fichier": m["fichier"],
             "attendu": m.get("attendu", "tué"), "story": m.get("story", "")}
        fichier = copie / m["fichier"]
        texte = fichier.read_text(encoding="utf-8")
        n = texte.count(m["avant"])
        sel = tuple(m["tests"])
        if n != 1:
            r.update(verdict="orphelin", detail=f"`avant` trouvé {n} fois")
            pire = max(pire, 2)
        elif base[sel][0] != "vert" or base[sel][1] == 0:
            r.update(verdict="invalide",
                     detail=f"sélection {'vide' if base[sel][1] == 0 else 'non verte'} sur le code intact ({base[sel][0]})")
            pire = max(pire, 3)
        else:
            fichier.write_text(texte.replace(m["avant"], m["apres"], 1), encoding="utf-8")
            try:
                issue, _, duree = jouer(copie, cible, list(sel), a.delai)
            finally:
                fichier.write_text(texte, encoding="utf-8")
            r["duree_s"] = round(duree, 1)
            if issue in ("rouge", "vert"):
                r["verdict"] = "tué" if issue == "rouge" else "survivant"
                if r["verdict"] != r["attendu"]:
                    r["ecart"] = ("survivant non déclaré" if r["verdict"] == "survivant"
                                  else f"déclaré survivant ({r['story']}) mais tué : mettre la ligne à jour")
                    pire = max(pire, 1)
            else:
                r.update(verdict="invalide", detail=("le mutant ne compile pas : il ne prouve rien"
                                                     if issue == "compile" else "délai dépassé"))
                pire = max(pire, 3)
        resultats.append(r)

    dossier = racine / a.rapport
    dossier.mkdir(parents=True, exist_ok=True)
    (dossier / "mutants.json").write_text(json.dumps(resultats, ensure_ascii=False, indent=1), encoding="utf-8")
    lignes = ["| Mutant | Protège | Attendu | Verdict | Écart |", "|---|---|---|---|---|"]
    for r in resultats:
        lignes.append(f"| {r['id']} | {r['protege']} | {r['attendu']}{' (' + r['story'] + ')' if r['story'] else ''} "
                      f"| {r['verdict']} | {r.get('ecart') or r.get('detail') or ''} |")
    (dossier / "rapport.md").write_text("\n".join(lignes) + "\n", encoding="utf-8")
    tues = sum(r["verdict"] == "tué" for r in resultats)
    surv = sum(r["verdict"] == "survivant" for r in resultats)
    print(f"mutants : {len(resultats)} joués, {tues} tués, {surv} survivants")
    for r in resultats:
        if r.get("ecart") or r["verdict"] in ("orphelin", "invalide"):
            print(f"  🔴 {r['id']} ({r['protege']}, {r['fichier']}) : {r.get('ecart') or r.get('detail')}")
    print("mutants : " + ("🟢" if pire == 0 else "🔴") + f" rapport : {a.rapport}/rapport.md")
    return pire


if __name__ == "__main__":
    sys.exit(main())
