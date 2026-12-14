# Sourcé par harness/autotest.sh, harness/autotest-containerfile.sh et harness/autotest-tranche.sh :
# (re)crée le mini-dépôt jetable dans $T/d à partir des scripts de $H. Attend H et T.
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
