#!/usr/bin/env bash
# Gate `harnais` : les gates sont eux-mêmes testés (story 0.1). Un gate qui peut passer au vert à
# tort ne prouve rien. Sur un mini-dépôt jetable (un crate sans dépendance, hors ligne) :
#   mutants  tué (0), survivant non déclaré (1), survivant déclaré (0), déclaré mais tué (1),
#            orphelin (2), sélection vide (3), mutant qui ne compile pas (3), catalogue mal formé (4) ;
#            sélection par script du harnais : tué (0), vide (3), script introuvable (4) ;
#   lint     un avertissement clippy semé → rouge, nommé « lint » ;
#   plancher une licence refusée → rouge « deny » ; un secret semé → rouge « secrets » ;
#   verify   un domaine qui dépend d'un crate non permis → rouge « V2 » ; un binaire de tranche qui
#            lie un autre module → rouge « V5 » ; un lien versionné hors du dépôt → rouge « V6 » ;
#   doc-vivante un scénario non lié, un test renommé, un jeton dans un scénario → rouge ;
#   rendu    l'OS associé en racine, un OS fautif corrigé, une ouverture élargie, le socle pris
#            par une plage → rouge ;
#   verrou   un gate lourd attend qu'un autre rende le verrou commun, il ne joue pas en double ;
#   a-confirmer un marquage hors inventaire, un repère périmé, un état hors liste → rouge ;
#   plancher images et migrations (lettre, point 5) : harness/autotest-plancher.sh ;
#   livraison le smoke de l'OS livré (story 4.5) : harness/autotest-livraison.sh.
set -uo pipefail
H="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
T="$(mktemp -d)"
# KZ_GARDER=1 garde le mini-dépôt pour l'enquête (son chemin est affiché).
if [ -n "${KZ_GARDER:-}" ]; then echo "mini-dépôt gardé : $T"; else trap 'rm -rf "$T"' EXIT; fi
echec=0
ok() { echo "  ✓ $1"; }
ko() { echo "  ✗ $1"; echec=1; }

mini() {  # (re)crée le mini-dépôt propre dans $T/d
  rm -rf "$T/d"; mkdir -p "$T/d/mini-domain/src" "$T/d/harness" "$T/d/tests/mutants"
  cp "$H"/commun.sh "$H"/verify.sh "$H"/run-lint.sh "$H"/run-plancher.sh "$H"/gitleaks.toml \
     "$H"/juge-images.py "$H"/plancher-migrations.sh "$T/d/harness/"
  cp "$H/../deny.toml" "$H/../clippy.toml" "$T/d/"
  cat > "$T/d/Cargo.toml" <<'TOML'
[workspace]
members = ["mini-domain"]
resolver = "3"
[workspace.lints.clippy]
pedantic = { level = "warn", priority = -1 }
TOML
  cat > "$T/d/mini-domain/Cargo.toml" <<'TOML'
[package]
name = "mini-domain"
version = "0.1.0"
edition = "2024"
license = "AGPL-3.0-or-later"
publish = false
[lints]
workspace = true
TOML
  cat > "$T/d/mini-domain/src/lib.rs" <<'RS'
//! Règle d'âge, pour l'autotest du harnais.

/// Vrai pour un majeur.
#[must_use]
pub const fn accepte(age: u32) -> bool {
    age >= 18
}

/// Nom nettoyé.
#[must_use]
pub fn libelle(nom: &str) -> String {
    nom.trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mineur_refuse() {
        assert!(!accepte(17));
    }

    #[test]
    fn majeur_accepte() {
        assert!(accepte(30));
    }

    #[test]
    fn libelle_existe() {
        assert!(!libelle(" a ").is_empty());
    }
}
RS
  : > "$T/d/SECURITY.md"; : > "$T/d/AGENTS.md"
  (cd "$T/d" && cargo generate-lockfile --offline -q 2>/dev/null)
}
export CARGO_TARGET_DIR="$T/cible" KZ_VERROU="$T/verrou.lock"

# --- mutants ---
mini
cas() {  # nom, code attendu, catalogue
  printf '%s\n' "$3" > "$T/d/tests/mutants/catalogue.toml"
  python3 "$H/mutants.py" --racine "$T/d" --travail "$T/travail" --rapport rapports-mutants >/dev/null 2>&1
  local c=$?
  if [ "$c" -eq "$2" ]; then ok "mutants : $1 (code $c)"; else ko "mutants : $1 : code $c, attendu $2"; fi
}
M='[[mutant]]
id = "M-R-age-1"
protege = "R-age"
fichier = "mini-domain/src/lib.rs"'
cas "tué" 0 "$M
avant = \"age >= 18\"
apres = \"age >= 17\"
tests = [\"mini-domain\"]"
cas "survivant non déclaré" 1 "$M
avant = \"nom.trim().to_owned()\"
apres = \"nom.to_owned()\"
tests = [\"mini-domain\"]"
cas "survivant déclaré" 0 "$M
avant = \"nom.trim().to_owned()\"
apres = \"nom.to_owned()\"
tests = [\"mini-domain\"]
attendu = \"survivant\"
story = \"TE-1\""
cas "survivant déclaré mais tué" 1 "$M
avant = \"age >= 18\"
apres = \"age >= 17\"
tests = [\"mini-domain\"]
attendu = \"survivant\"
story = \"TE-1\""
cas "orphelin" 2 "$M
avant = \"age > 99\"
apres = \"age > 98\"
tests = [\"mini-domain\"]"
cas "sélection vide" 3 "$M
avant = \"age >= 18\"
apres = \"age >= 17\"
tests = [\"mini-domain::aucun_test_de_ce_nom\"]"
cas "mutant qui ne compile pas" 3 "$M
avant = \"age >= 18\"
apres = \"age >= \\\"18\\\"\"
tests = [\"mini-domain\"]"
cas "catalogue mal formé" 4 "$M
avant = \"age >= 18\""
# Sélection par script du harnais : le script compte ses cas par des lignes « ✓ ».
printf '#!/usr/bin/env bash\ngrep -q "age >= 18" mini-domain/src/lib.rs || exit 1\necho "  ✓ seuil"\n' > "$T/d/harness/regle.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$T/d/harness/muet.sh"
cas "script : tué" 0 "$M
avant = \"age >= 18\"
apres = \"age >= 17\"
tests = [\"script:harness/regle.sh\"]"
cas "script : sélection vide" 3 "$M
avant = \"age >= 18\"
apres = \"age >= 17\"
tests = [\"script:harness/muet.sh\"]"
cas "script introuvable" 4 "$M
avant = \"age >= 18\"
apres = \"age >= 17\"
tests = [\"script:harness/absent.sh\"]"

# --- lint : un avertissement semé ---
mini
sed -i 's/pub fn libelle(nom: &str) -> String {/pub fn libelle(nom: \&str) -> String {\n    let inutile = 1;/' "$T/d/mini-domain/src/lib.rs"
s="$(KZ_RACINE="$T/d" bash "$T/d/harness/run-lint.sh" 2>&1)"; c=$?
if [ "$c" -ne 0 ] && grep -q "lint: 🔴" <<<"$s"; then ok "lint : avertissement semé → rouge nommé"; else ko "lint : avertissement semé non vu (code $c)"; fi
mini
KZ_RACINE="$T/d" bash "$T/d/harness/run-lint.sh" >/dev/null 2>&1 && ok "lint : mini-dépôt propre → vert" || ko "lint : mini-dépôt propre rouge"

# --- plancher : licence refusée, puis secret semé ---
P=(env KZ_RACINE="$T/d" KZ_DENY_HORS_LIGNE=1 KZ_DENY_CONTROLES="licenses bans sources" KZ_SBOM=0)
mini
s="$("${P[@]}" bash "$T/d/harness/run-plancher.sh" 2>&1)"; c=$?
[ "$c" -eq 0 ] && ok "plancher : mini-dépôt propre → vert" || ko "plancher : mini-dépôt propre rouge : $(tail -1 <<<"$s")"
sed -i 's/^license = .*/license = "SSPL-1.0"/' "$T/d/mini-domain/Cargo.toml"
s="$("${P[@]}" bash "$T/d/harness/run-plancher.sh" 2>&1)"; c=$?
if [ "$c" -ne 0 ] && grep -q "deny" <<<"$s"; then ok "plancher : licence refusée → rouge « deny »"; else ko "plancher : licence refusée non vue (code $c)"; fi
mini
# Clé de démonstration publiée par AWS dans sa documentation, jamais valide ; semée puis détruite.
printf 'aws_access_key_id = "AKIA%s"\naws_secret_access_key = "%s"\n' "IOSFODNN7EXAMPLF" "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEZ" > "$T/d/semis.txt"
s="$("${P[@]}" bash "$T/d/harness/run-plancher.sh" 2>&1)"; c=$?
if [ "$c" -ne 0 ] && grep -q "secrets" <<<"$s"; then ok "plancher : secret semé → rouge « secrets »"; else ko "plancher : secret semé non vu (code $c)"; fi
mini
printf 'FROM scratch\n' > "$T/d/mini-domain/Containerfile"
s="$("${P[@]}" bash "$T/d/harness/run-plancher.sh" 2>&1)"; c=$?
if [ "$c" -ne 0 ] && grep -q "images" <<<"$s"; then ok "plancher : Containerfile sans analyse d'image → rouge « images »"; else ko "plancher : Containerfile non analysé non vu (code $c)"; fi
# Story D.1 : un Containerfile qui se déclare analysé par une variable absente de versions.env reste rouge.
mini
printf '# plancher: FICTIVE_IMAGE\nFROM scratch\n' > "$T/d/mini-domain/Containerfile"
s="$("${P[@]}" bash "$T/d/harness/run-plancher.sh" 2>&1)"; c=$?
if [ "$c" -ne 0 ] && grep -q "images" <<<"$s"; then ok "plancher : Containerfile déclaré par une variable absente → rouge « images »"; else ko "plancher : Containerfile déclaré sans image épinglée non vu (code $c)"; fi

# --- verify : domaine impur ---
mini
sed -i 's/^\[lints\]/[dependencies]\nmini-adaptateur = { path = "..\/mini-adaptateur" }\n[lints]/' "$T/d/mini-domain/Cargo.toml"
mkdir -p "$T/d/mini-adaptateur/src"; echo "//! Adaptateur de l'autotest." > "$T/d/mini-adaptateur/src/lib.rs"
printf '[package]\nname = "mini-adaptateur"\nversion = "0.1.0"\nedition = "2024"\nlicense = "AGPL-3.0-or-later"\npublish = false\n' > "$T/d/mini-adaptateur/Cargo.toml"
sed -i 's/members = \["mini-domain"\]/members = ["mini-domain", "mini-adaptateur"]/' "$T/d/Cargo.toml"
s="$(KZ_RACINE="$T/d" bash "$T/d/harness/verify.sh" 2>&1)"; c=$?
if [ "$c" -ne 0 ] && grep -q "V2" <<<"$s"; then ok "verify : domaine impur → rouge « V2 »"; else ko "verify : domaine impur non vu (code $c) $s"; fi

# --- verify : binaire de tranche qui lie un autre module ---
mini
for c in kongruenz-monolith intrus-domain; do
  mkdir -p "$T/d/$c/src"; echo "//! Crate de l'autotest." > "$T/d/$c/src/lib.rs"
  printf '[package]\nname = "%s"\nversion = "0.1.0"\nedition = "2024"\nlicense = "AGPL-3.0-or-later"\npublish = false\n' "$c" > "$T/d/$c/Cargo.toml"
done
printf '[dependencies]\nintrus-domain = { path = "../intrus-domain" }\n' >> "$T/d/kongruenz-monolith/Cargo.toml"
sed -i 's/members = \["mini-domain"\]/members = ["mini-domain", "kongruenz-monolith", "intrus-domain"]/' "$T/d/Cargo.toml"
s="$(KZ_RACINE="$T/d" bash "$T/d/harness/verify.sh" 2>&1)"; c=$?
if [ "$c" -ne 0 ] && grep -q "V5" <<<"$s"; then ok "verify : tranche qui lie un autre module → rouge « V5 »"; else ko "verify : tranche non bornée (code $c) $s"; fi
# Story 2.3 : V5 nomme ses crates ; l'adaptateur HTTP de l'associé passe, un autre crate
# « associe-* » rougit (le préfixe ne suffit plus).
mini
for c in kongruenz-monolith associe-http associe-intrus; do
  mkdir -p "$T/d/$c/src"; echo "//! Crate de l'autotest." > "$T/d/$c/src/lib.rs"
  printf '[package]\nname = "%s"\nversion = "0.1.0"\nedition = "2024"\nlicense = "AGPL-3.0-or-later"\npublish = false\n' "$c" > "$T/d/$c/Cargo.toml"
done
printf '[dependencies]\nassocie-http = { path = "../associe-http" }\n' >> "$T/d/kongruenz-monolith/Cargo.toml"
sed -i 's/members = \["mini-domain"\]/members = ["mini-domain", "kongruenz-monolith", "associe-http", "associe-intrus"]/' "$T/d/Cargo.toml"
s="$(KZ_RACINE="$T/d" bash "$T/d/harness/verify.sh" 2>&1)"; c=$?
if ! grep -q "V5" <<<"$s"; then ok "verify : tranche qui lie l'adaptateur HTTP de l'associé → pas de « V5 »"; else ko "verify : adaptateur HTTP refusé par V5 (code $c) $s"; fi
printf 'associe-intrus = { path = "../associe-intrus" }\n' >> "$T/d/kongruenz-monolith/Cargo.toml"
s="$(KZ_RACINE="$T/d" bash "$T/d/harness/verify.sh" 2>&1)"; c=$?
if [ "$c" -ne 0 ] && grep -q "V5 le binaire de la tranche lie associe-intrus" <<<"$s"; then ok "verify : tranche qui lie un autre crate associe-* → rouge « V5 »"; else ko "verify : associe-intrus non vu (code $c) $s"; fi

# --- verify : lien versionné qui sort du dépôt ---
mini
( cd "$T/d" && git init -q && ln -s ../../foyer-voisin hors && git add -A && git -c user.name=t -c user.email=t@t commit -qm t )
s="$(KZ_RACINE="$T/d" bash "$T/d/harness/verify.sh" 2>&1)"; c=$?
if [ "$c" -ne 0 ] && grep -q "V6" <<<"$s"; then ok "verify : lien hors du dépôt → rouge « V6 »"; else ko "verify : lien hors du dépôt non vu (code $c) $s"; fi

# --- doc-vivante : lien absent, test renommé, secret ---
mini
cp "$H/run-doc-vivante.sh" "$T/d/harness/"; mkdir -p "$T/d/docs/vivante"
dv() { printf 'Fonctionnalité: x\n  %s\n  Scénario: s\n    Alors %s\n' "$1" "$2" > "$T/d/docs/vivante/a.feature"
       KZ_RACINE="$T/d" bash "$T/d/harness/run-doc-vivante.sh" 2>&1; }
s="$(dv @test:a-lier ok)"; c=$?
if [ "$c" -ne 0 ] && grep -q "lien" <<<"$s"; then ok "doc-vivante : scénario sans test → rouge"; else ko "doc-vivante : scénario sans test non vu (code $c)"; fi
s="$(dv @test:mini-domain/src/lib.rs::renomme ok)"; c=$?
if [ "$c" -ne 0 ] && grep -q "cible" <<<"$s"; then ok "doc-vivante : test renommé → rouge"; else ko "doc-vivante : test renommé non vu (code $c)"; fi
s="$(dv @test:mini-domain/src/lib.rs::mineur_refuse 'hvs.ABCDEFGHIJKL passe')"; c=$?
if [ "$c" -ne 0 ] && grep -q "secret" <<<"$s"; then ok "doc-vivante : jeton dans un scénario → rouge"; else ko "doc-vivante : jeton non vu (code $c)"; fi
s="$(dv @test:mini-domain/src/lib.rs::mineur_refuse ok)"; c=$?
if [ "$c" -eq 0 ]; then ok "doc-vivante : scénario lié → vert"; else ko "doc-vivante : scénario lié refusé (code $c) $s"; fi

# --- rendu : le gate du terrain sait rougir (sur une copie de deploiement/) ---
rendu() {  # rendu <libellé> <motif attendu dans la sortie> <mutation shell sur $T/r>
  rm -rf "$T/r"; mkdir -p "$T/r/harness"; cp -r "$H/../deploiement" "$T/r/"; cp "$H/commun.sh" "$H/run-rendu.sh" "$T/r/harness/"
  ( cd "$T/r" && eval "$3" )
  s="$(KZ_RACINE="$T/r" bash "$T/r/harness/run-rendu.sh" 2>&1)"; c=$?
  if [ "$c" -ne 0 ] && grep -q -- "$2" <<<"$s"; then ok "rendu : $1 → rouge"; else ko "rendu : $1 non vu (code $c)"; fi
}
rendu "OS associé en racine" "REFUS racine" \
  "sed -i 's/^  utilisateur: 10001/  utilisateur: 0/' deploiement/applicatif/os-associe/values.yaml"
rendu "OS fautif devenu conforme" "racine : accepté" \
  "sed -i 's/^  utilisateur: 0/  utilisateur: 10001/' deploiement/tests/os-fautifs/racine/values.yaml"
rendu "ouverture élargie à tout port" "ouverture-differente" \
  "sed -i '/ports:/,\$d' deploiement/plomberie/composants/ouvertures/associe-vers-os/entree/networkpolicy.yaml"
rendu "socle pris par une plage" "version-socle" \
  "sed -i 's/^  version: 0.1.0$/  version: \">=0.1.0\"/' deploiement/applicatif/os-associe/Chart.yaml"

# --- verrou commun : une place prise, un second gate passe ; toutes prises, il attend ---
( flock -o "$KZ_VERROU" sleep 3 ) &
sleep 0.5
debut=$(date +%s)
( source "$H/commun.sh"; KZ_VERROU_PLACES=2 lourd true )
attente=$(( $(date +%s) - debut )); wait
[ "$attente" -lt 2 ] && ok "verrou : une place libre, le second gate passe (${attente} s)" || ko "verrou : seconde place non prise (${attente} s)"
( flock -o "$KZ_VERROU" sleep 3 ) & ( flock -o "$KZ_VERROU.2" sleep 3 ) &
sleep 0.5
debut=$(date +%s)
( source "$H/commun.sh"; KZ_VERROU_PLACES=2 lourd true )
attente=$(( $(date +%s) - debut )); wait
[ "$attente" -ge 2 ] && ok "verrou : deux places prises, le troisième gate a attendu ${attente} s" || ko "verrou : pas d'attente (${attente} s)"
( source "$H/commun.sh"; KZ_VERROU_PLACES=2 lourd sh -c 'exit 3' ); c=$?
[ "$c" -eq 3 ] && ok "verrou : le code de la commande est rendu tel quel" || ko "verrou : code $c au lieu de 3"
( flock -o "$KZ_VERROU" sleep 3 ) &
sleep 0.5
( set -e; source "$H/commun.sh"; KZ_VERROU_PLACES=2 lourd true ); c=$?; wait
[ "$c" -eq 0 ] && ok "verrou : sous set -e, une place prise ne fait pas sortir le gate" || ko "verrou : sous set -e, sortie $c"

# --- a-confirmer : marquage absent de l'inventaire, repère périmé, état hors liste ---
A="$T/ac"; rm -rf "$A"; mkdir -p "$A/harness" "$A/docs/pilotage"; cp "$H/commun.sh" "$H/run-a-confirmer.sh" "$A/harness/"
printf 'Ligne une.\nLe délai est de 5 jours [à\nconfirmer].\n' > "$A/docs/note.md"
ac() { printf '| n | Fichier | Repère | A | État | S | Qui |\n|---|---|---|---|---|---|---|\n%s\n' "$1" > "$A/docs/pilotage/a-confirmer.md"
       KZ_RACINE="$A" bash "$A/harness/run-a-confirmer.sh" 2>&1; }
s="$(ac '| 1 | `docs/autre.md` | `délai` | a | toujours marqué | — | PO |')"; c=$?
if [ "$c" -ne 0 ] && grep -q "absent de l'inventaire" <<<"$s"; then ok "a-confirmer : marquage hors inventaire → rouge"; else ko "a-confirmer : marquage hors inventaire non vu (code $c)"; fi
s="$(ac '| 1 | `docs/note.md` | `délai est de 7 jours` | a | toujours marqué | — | PO |')"; c=$?
if [ "$c" -ne 0 ] && grep -q "plus près d'aucun" <<<"$s"; then ok "a-confirmer : repère périmé → rouge"; else ko "a-confirmer : repère périmé non vu (code $c)"; fi
s="$(ac '| 1 | `docs/note.md` | `délai est de 5 jours` | a | vrai sans doute | — | PO |')"; c=$?
if [ "$c" -ne 0 ] && grep -q "hors de" <<<"$s"; then ok "a-confirmer : état hors liste → rouge"; else ko "a-confirmer : état hors liste non vu (code $c)"; fi
MQ="à"" confirmer"  # écrit en deux morceaux : ce script n'est pas lui-même un marquage
printf 'Délai A, %s.\nDélai B, %s.\n' "$MQ" "$MQ" > "$A/docs/voisins.md"
s="$(ac '| 1 | `docs/voisins.md` | `Délai A` | a | toujours marqué | — | PO |
| 2 | `docs/note.md` | `délai est de 5 jours` | a | toujours marqué | — | PO |')"; c=$?
if [ "$c" -ne 0 ] && grep -q "voisins.md:2" <<<"$s"; then ok "a-confirmer : marquage voisin non couvert par le repère d'à côté → rouge"; else ko "a-confirmer : marquage voisin couvert à tort (code $c)"; fi
rm "$A/docs/voisins.md"
s="$(ac '| 1 | `docs/note.md` | `délai est de 5 jours` | a | toujours marqué | — | PO |')"; c=$?
if [ "$c" -eq 0 ]; then ok "a-confirmer : marquage coupé en fin de ligne, inventorié → vert"; else ko "a-confirmer : inventaire juste refusé (code $c) $s"; fi

# --- plancher : conteneurs et migrations (lettre, point 5) ---
bash "$H/autotest-plancher.sh" || echec=1

# --- livraison locale : le smoke de l'OS (story 4.5) ---
bash "$H/autotest-livraison.sh" || echec=1

[ "$echec" -eq 0 ] && echo "harnais: 🟢 les gates savent rougir." || echo "harnais: 🔴 un gate passe au vert à tort."
exit "$echec"
