#!/usr/bin/env bash
# CI locale : l'entrée unique qui rejoue tous les gates bloquants, mêmes commandes qu'une CI
# hébergée (les minutes hébergées sont payantes : on boucle ici). S'arrête au premier rouge et nomme
# le gate fautif. Les gates lourds (compilation) attendent chacun le verrou commun du poste.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"; H="$ROOT/harness"
source "$ROOT/harness/commun.sh"
run() {
  local nom="$1"; shift
  echo ""; echo "▶ $nom"
  "$@" || { local c=$?; echo ""; echo "ci: 🔴 gate « $nom » rouge (code $c)."; exit "$c"; }
}
run verify   bash "$ROOT/harness/verify.sh"        # formatage, pureté des domaines, fichiers de sécurité
run plancher bash "$ROOT/harness/run-plancher.sh"  # secrets, cargo deny, SBOM, images, migrations
run lint     bash "$ROOT/harness/run-lint.sh"      # clippy -D warnings
run unit     bash "$ROOT/harness/run-tests.sh"     # cargo test
run contrat  bash "$ROOT/harness/run-contrat.sh"   # ADR-013 : schémas et types d'accord
run doc-vivante bash "$ROOT/harness/run-doc-vivante.sh" # T.1 : chaque scénario lié à un test qui existe
run mutants  bash "$ROOT/harness/run-mutants.sh"   # mutants déclarés
run rendu    bash "$ROOT/harness/run-rendu.sh"     # terrain rendu sans grappe : garde-fous, plomberie
run harnais  lourd bash "$ROOT/harness/autotest.sh" # les gates savent rougir
run a-confirmer bash "$ROOT/harness/run-a-confirmer.sh" # T.2 : inventaire des points marqués à jour
# Gate `services` : lève des conteneurs éphémères kz-test-*, donc derrière KZ_SERVICES=1.
if [ -n "${KZ_SERVICES:-}" ]; then
  run services bash "$ROOT/harness/run-services.sh"   # adaptateurs contre de vrais services
else
  echo ""; echo "▷ services : non joué (KZ_SERVICES absent ; bash harness/run-services.sh)"
fi
# Terrain levé (k3d, plusieurs minutes, ~1 Go) : seulement sur demande. Se verrouille lui-même.
if [ "${KONGRUENZ_TERRAIN:-}" = 1 ]; then
  run terrain  bash "$ROOT/harness/run-terrain.sh"   # refus par défaut prouvé sur poste-k3d × dev
  # Story L.5 : contre la grappe LIVRÉE (kongruenz-livre, applications livrées) et le binaire sluis.
  run l5       bash "$ROOT/harness/run-l5.sh"        # déploiement consenti de bout en bout, chemin rouge
fi
# Reconstruction (story 4.6, ADR-020) : trois levées complètes, ~1 h ; seulement sur demande.
if [ "${KONGRUENZ_RECONSTRUCTION:-}" = 1 ]; then
  run reconstruction bash "$ROOT/harness/run-reconstruction.sh"   # poste sans grappe → base et OpenBao restaurés
fi
echo ""; echo "ci: 🟢 tous les gates bloquants sont verts."
