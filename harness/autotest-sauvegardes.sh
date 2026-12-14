#!/usr/bin/env bash
# Autotest des règles de la reconstruction (story 4.6, FR-033, ADR-020 ; harness/sauvegardes.sh), sans
# grappe ni Garage : un kit et des réponses S3 simulés.
#   - une archive sans sauvegarde de base (liste vide, ou HTTP ≠ 200) → refus : jamais de base vide ;
#   - une base neuve garde `initdb` et prend sa génération ; une base restaurée prend `recovery`
#     depuis l'archive de SA source, avec l'instant demandé, et archive dans sa propre génération ;
#   - une génération neuve sans source ne garde pas l'origine d'une restauration passée ;
#   - la source d'une reconstruction est la dernière génération RESTAURABLE, pas la dernière allouée.
# Appelé par harness/autotest.sh ; aussi la sélection `script:` des mutants M-FR-033-1 à 3.
set -uo pipefail
H="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
echec=0
ok() { echo "  ✓ $1"; }
ko() { echo "  ✗ $1"; echec=1; }
etape() { :; }
echec() { echo "  ✗ $*"; exit 1; }
# shellcheck source=harness/sauvegardes.sh
source "$H/sauvegardes.sh"
export KZ_SAUVEGARDES_ETAT="$T/etat"; mkdir -p "$T/etat/kit"

# S3 simulé : la réponse vient de $T/reponse (code puis corps).
s3() { sed 1d "$T/reponse" >"$T/s3.out"; head -1 "$T/reponse"; }
repondre() { printf '%s\n%s\n' "$1" "$2" >"$T/reponse"; }

repondre 200 '<ListBucketResult><Key>os-pg-g1/base/20261214T000000/data.tar</Key></ListBucketResult>'
( sauvegardes_source_presente 1 ) >/dev/null && ok "source avec sauvegarde de base → acceptée" || ko "source avec sauvegarde de base refusée"
repondre 200 '<ListBucketResult></ListBucketResult>'
( sauvegardes_source_presente 1 ) >/dev/null && ko "archive vide acceptée : base vide en silence" || ok "archive sans sauvegarde de base → refus"
repondre 200 '<ListBucketResult><Key>os-pg-g2/base/x/data.tar</Key></ListBucketResult>'
( sauvegardes_source_presente 1 ) >/dev/null && ko "sauvegarde d'une autre génération prise pour la source" || ok "sauvegarde d'une autre génération → refus"
repondre 403 ''
( sauvegardes_source_presente 1 ) >/dev/null && ko "archive illisible (403) acceptée" || ok "archive illisible → refus"

base="$(cd "$H/.." && pwd)/deploiement/applicatif/briques/zone-1/os-pg.yaml"
lire() {  # <fichier> <expression python sur c>
  python3 -c 'import sys, yaml; c = yaml.safe_load(open(sys.argv[1])); print(eval(sys.argv[2]))' "$1" "$2"
}
( sauvegardes_generation_neuve ) >/dev/null; cp "$base" "$T/g1.yaml"; ( sauvegardes_rendre_os_pg "$T/g1.yaml" ) >/dev/null
if [ "$(lire "$T/g1.yaml" 'list(c["spec"]["bootstrap"])')" = "['initdb']" ] && [ "$(lire "$T/g1.yaml" 'c["spec"]["backup"]["barmanObjectStore"]["serverName"]')" = os-pg-g1 ] \
   && [ "$(lire "$T/g1.yaml" '"externalClusters" in c["spec"]')" = False ]; then
  ok "base neuve : initdb, archive os-pg-g1"
else ko "base neuve mal rendue"; fi

( sauvegardes_generation_neuve 1 "2026-12-14 10:00:00.000000+00" ) >/dev/null; cp "$base" "$T/g2.yaml"; ( sauvegardes_rendre_os_pg "$T/g2.yaml" ) >/dev/null
if [ "$(lire "$T/g2.yaml" 'c["spec"]["bootstrap"]["recovery"]["source"]')" = origine ] \
   && [ "$(lire "$T/g2.yaml" 'c["spec"]["externalClusters"][0]["barmanObjectStore"]["serverName"]')" = os-pg-g1 ] \
   && [ "$(lire "$T/g2.yaml" 'c["spec"]["backup"]["barmanObjectStore"]["serverName"]')" = os-pg-g2 ] \
   && [ "$(lire "$T/g2.yaml" 'c["spec"]["bootstrap"]["recovery"]["recoveryTarget"]["targetTime"]')" = "2026-12-14 10:00:00.000000+00" ] \
   && [ "$(lire "$T/g2.yaml" 'c["spec"]["bootstrap"]["recovery"]["secret"]["name"]')" = os-pg-proprietaire ]; then
  ok "base restaurée : recovery depuis os-pg-g1 à l'instant demandé, archive os-pg-g2"
else ko "base restaurée mal rendue"; fi

( sauvegardes_generation_neuve ) >/dev/null; cp "$base" "$T/g3.yaml"; ( sauvegardes_rendre_os_pg "$T/g3.yaml" ) >/dev/null
[ "$(lire "$T/g3.yaml" 'list(c["spec"]["bootstrap"])')" = "['initdb']" ] && [ ! -e "$T/etat/kit/origine-g3" ] \
  && ok "génération neuve sans source : initdb, aucune origine" || ko "génération neuve sans source restaurée à tort"

# Une génération allouée n'est pas restaurable tant que sa livraison n'a pas gardé ses sauvegardes :
# une reconstruction ratée ne déplace pas la source.
echo 1 >"$T/etat/kit/restaurable"
[ "$(sv_restaurable)" = 1 ] && [ "$(sv_generation)" = 3 ] && ok "source des reconstructions : la dernière génération restaurable, pas la dernière allouée" \
  || ko "source des reconstructions confondue avec la dernière génération allouée"
( sauvegardes_restaurable ) >/dev/null 2>&1 && ko "génération sans parts d'OpenBao déclarée restaurable" || ok "génération sans parts d'OpenBao : non restaurable"
# Base restaurée : son origine reste lisible au rejeu (OpenBao jamais réinitialisé à neuf).
echo 2 >"$T/etat/kit/generation"
[ "$(sv_origine)" = 1 ] && ok "rejeu d'une base restaurée : origine relue (OpenBao restauré, jamais initialisé)" || ko "origine d'une base restaurée perdue au rejeu"
echo 3 >"$T/etat/kit/generation"
[ -z "$(sv_origine)" ] && ok "base neuve : aucune origine" || ko "base neuve prise pour une base restaurée"

[ "$echec" -eq 0 ] && echo "sauvegardes: 🟢 reconstruction : archive vide refusée, amorce et génération rendues" \
  || echo "sauvegardes: 🔴 une règle de la reconstruction ne tient pas"
exit "$echec"
