#!/usr/bin/env python3
"""Juge du plancher « vulnérabilités des conteneurs » (lettre de mission, point 5).

Lit les rapports JSON de Trivy (un par image, collectés par harness/run-plancher.sh) et rend le
verdict, sans réseau ni Docker : la collecte et le jugement sont séparés, l'autotest et les mutants
jugent des rapports figés.

Rouge (code 1) :
  - une image attendue sans rapport, ou un rapport vide ou illisible ;
  - une faille CRITICAL ou HIGH qui a un correctif (FixedVersion), sans exception valide pour CETTE
    image (et ce binaire, si l'exception nomme des chemins) ;
  - une exception mal formée : sans image, sans raison (`statement`), sans date de constat
    (`constate_le`), sans échéance (`expired_at`), échue, ou dont l'échéance dépasse le délai du plan
    de gestion des vulnérabilités compté depuis le constat (03b § 4 : 7 jours pour une critique, 30
    pour une haute). Aller au-delà est un arbitrage du PO, pas une exception : une exception qui
    porte `arbitrage` (la décision du PO au registre, citée : date et mots) peut aller jusqu'à deux
    délais du plan depuis le constat (14 jours pour une critique, 60 pour une haute), jamais plus ;
    une prolongation de plus est une correction, pas une exception (décision du PO du 2026-12-17).
Une image dont Trivy ne reconnaît aucun composant (pas de `Results`) est dite « rien d'analysable » :
elle ne rougit pas, elle n'est pas non plus comptée comme saine. Une exception qui ne couvre plus
rien est signalée, sans rougir (comme cargo deny).

Fichier d'exceptions : la forme d'ignorance de Trivy (`vulnerabilities: [{id, statement,
expired_at, paths}]`), plus deux clés exigées ici : `images` (références exactes, telles que dans
deploiement/versions.env) et `constate_le`. Bibliothèque standard et PyYAML.
"""
from __future__ import annotations

import argparse
import datetime as dt
import json
import sys
from pathlib import Path

import yaml

GRAVES = ("CRITICAL", "HIGH")
DELAI_JOURS = {"CRITICAL": 7, "HIGH": 30}


def date(v):
    if isinstance(v, dt.date):
        return v
    try:
        return dt.date.fromisoformat(str(v))
    except ValueError:
        return None


def lire_exceptions(chemin: Path, aujourdhui: dt.date) -> tuple[list[dict], list[str]]:
    erreurs: list[str] = []
    if not chemin.exists():
        return [], []
    try:
        donnees = yaml.safe_load(chemin.read_text(encoding="utf-8")) or {}
    except yaml.YAMLError as e:
        return [], [f"exceptions illisibles : {e}"]
    exceptions: list[dict] = []
    for i, e in enumerate(donnees.get("vulnerabilities") or []):
        ou = f"exception n°{i + 1} ({e.get('id', '?')})"
        images = e.get("images") or []
        if not e.get("id") or not isinstance(images, list) or not images:
            erreurs.append(f"{ou} : sans identifiant ou sans `images` (portée par image exigée)")
            continue
        if not str(e.get("statement") or "").strip():
            erreurs.append(f"{ou} : sans raison (`statement`)")
        constat, echeance = date(e.get("constate_le")), date(e.get("expired_at"))
        facteur = 2 if str(e.get("arbitrage") or "").strip() else 1
        if constat is None or echeance is None:
            erreurs.append(f"{ou} : sans date de constat (`constate_le`) ou sans échéance (`expired_at`), AAAA-MM-JJ")
            continue
        if echeance < aujourdhui:
            erreurs.append(f"{ou} : échue le {echeance} ; corriger, ou arbitrage du PO")
        if constat > aujourdhui or (echeance - constat).days > DELAI_JOURS["HIGH"] * facteur:
            erreurs.append(f"{ou} : échéance {echeance} au-delà de {DELAI_JOURS['HIGH'] * facteur} jours après le constat du {constat} ; arbitrage du PO")
        exceptions.append({"id": e["id"], "images": set(map(str, images)), "paths": set(e.get("paths") or []),
                           "constat": constat, "echeance": echeance, "servie": False, "facteur": facteur})
    return exceptions, erreurs


def couvrante(exceptions: list[dict], vid: str, image: str, cible: str) -> dict | None:
    for ex in exceptions:
        if ex["id"] == vid and image in ex["images"] and (not ex["paths"] or cible in ex["paths"]):
            return ex
    return None


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--rapports", required=True, help="dossier des rapports JSON de Trivy")
    p.add_argument("--images", required=True, help="fichier : une image attendue et son rapport par ligne (« image<TAB>rapport.json »)")
    p.add_argument("--exceptions", required=True, help="fichier d'exceptions au format d'ignorance de Trivy")
    p.add_argument("--aujourdhui", default=dt.date.today().isoformat())
    a = p.parse_args()

    aujourdhui = dt.date.fromisoformat(a.aujourdhui)
    exceptions, erreurs = lire_exceptions(Path(a.exceptions), aujourdhui)
    saines = 0
    attendues = [l.split("\t") for l in Path(a.images).read_text(encoding="utf-8").splitlines() if l.strip()]
    for image, nom in attendues:
        rapport = Path(a.rapports) / nom
        try:
            donnees = json.loads(rapport.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            erreurs.append(f"{image} : rapport absent ou illisible ({nom})")
            continue
        if not isinstance(donnees, dict) or not donnees.get("ArtifactName") or not donnees.get("Metadata"):
            erreurs.append(f"{image} : rapport vide ({nom})")
            continue
        if not donnees.get("Results"):
            print(f"  ⚠ image {image} : rien d'analysable (Trivy ne reconnaît aucun composant) ; ni saine ni rouge")
            continue
        graves = 0
        for r in donnees["Results"]:
            for v in r.get("Vulnerabilities") or []:
                gravite = v.get("Severity", "UNKNOWN")
                if gravite not in GRAVES or not v.get("FixedVersion"):
                    continue
                vid = v.get("VulnerabilityID", "?")
                ex = couvrante(exceptions, vid, image, r.get("Target", ""))
                if ex is not None:
                    ex["servie"] = True
                    if (ex["echeance"] - ex["constat"]).days > DELAI_JOURS[gravite] * ex["facteur"]:
                        erreurs.append(f"{image} : {vid} ({gravite}) : exception au-delà de {DELAI_JOURS[gravite] * ex['facteur']} jours après le constat")
                    continue
                graves += 1
                erreurs.append(f"{image} : {vid} {gravite} dans {v.get('PkgName', '?')} "
                               f"{v.get('InstalledVersion', '?')}, corrigée en {v['FixedVersion']}")
        saines += graves == 0
        print(f"  {'✓' if graves == 0 else '✗'} image {image} : {graves} faille(s) critique(s) ou haute(s) corrigeable(s) hors exception")
    for ex in exceptions:
        if not ex["servie"]:
            print(f"  ⚠ exception sans objet (aucune image ne la porte) : {ex['id']}")
    if erreurs:
        print("images : 🔴", *erreurs, sep="\n  ")
        return 1
    servies = [ex for ex in exceptions if ex["servie"]]
    prochaine = min((ex["echeance"] for ex in servies), default=None)
    print(f"images : 🟢 {saines} image(s) sans faille critique ou haute corrigeable hors exception datée"
          + (f" ; {len(servies)} constat(s) daté(s) en cours, premier échu le {prochaine}" if servies else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main())
