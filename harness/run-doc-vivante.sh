#!/usr/bin/env bash
# Gate `doc-vivante` (story T.1, PRD § 9) : chaque scénario de docs/vivante/*.feature est lié à un
# test qui existe, et aucun ne contient de jeton, de clé ni de donnée réelle (exit 0 = 🟢).
#   lien     chaque « Scénario » porte au moins une étiquette @test:<fichier>::<fonction> ;
#            @test:a-lier compte comme absent ;
#   cible    le fichier existe et contient « fn <fonction>( » : un test renommé casse le lien ;
#   secret   aucun JWT, aucune clé PEM, aucun jeton OpenBao, aucune adresse électronique.
# Le gate rejoue les tests liés (cargo test sur leur crate) si KZ_DOC_VIVANTE_REJOUER=1 ; la
# story 4.5 les rejoue contre le binaire déployé.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/commun.sh"
cd "$KZ_RACINE"
python3 - "$KZ_RACINE" <<'PY'
import pathlib, re, sys
racine = pathlib.Path(sys.argv[1])
secret = re.compile(r"eyJ[A-Za-z0-9_-]{8,}\.|-----BEGIN [A-Z ]*KEY-----|\bhvs\.[A-Za-z0-9]{8,}|[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[a-z]{2,}")
rouge = []
fichiers = sorted((racine / "docs/vivante").glob("*.feature"))
if not fichiers:
    rouge.append("aucun fichier docs/vivante/*.feature")
n = 0
for f in fichiers:
    etiquettes = []
    for i, l in enumerate(f.read_text(encoding="utf-8").splitlines(), 1):
        if secret.search(l):
            rouge.append(f"secret : {f.name}:{i} ressemble à un jeton, une clé ou une adresse")
        s = l.strip()
        if s.startswith("@"):
            etiquettes += s.split()
        elif s.startswith(("Scénario:", "Scenario:")):
            n += 1
            nom = s.split(":", 1)[1].strip()
            liens = [e[len("@test:"):] for e in etiquettes if e.startswith("@test:") and e != "@test:a-lier"]
            if not liens:
                rouge.append(f"lien : « {nom} » n'est lié à aucun test")
            for lien in liens:
                chemin, _, fonction = lien.partition("::")
                p = racine / chemin
                if not fonction or not p.is_file():
                    rouge.append(f"cible : « {nom} » → {lien} : fichier absent")
                elif not re.search(rf"\bfn {re.escape(fonction)}\s*[(<]", p.read_text(encoding="utf-8")):
                    rouge.append(f"cible : « {nom} » → {lien} : fonction absente (test renommé ?)")
            etiquettes = []
for r in rouge:
    print("  ✗", r)
if rouge:
    print(f"doc-vivante: 🔴 {len(rouge)} écart(s) sur {n} scénario(s).")
    sys.exit(1)
print(f"doc-vivante: 🟢 {n} scénario(s), chacun lié à un test qui existe, sans secret.")
PY
if [ "${KZ_DOC_VIVANTE_REJOUER:-0}" = 1 ]; then
  lourd cargo test --quiet --workspace >/dev/null || { echo "doc-vivante: 🔴 un test lié échoue."; exit 1; }
fi
