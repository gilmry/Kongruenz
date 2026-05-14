# Kongruenz — Makefile racine
#
# Convention Méthode Maury : `make help` énumère les targets.
# La couche IaC est dans `infrastructure/Makefile.infra` (paramétrée
# ENV/ARCH/SITE).

-include infrastructure/Makefile.infra

.PHONY: help dev build test test-unit test-bdd test-e2e lint format audit \
        check-architecture install-hooks setup migrate clean

help:
	@echo "Kongruenz — cibles principales :"
	@echo "  Développement  : dev, build, clean"
	@echo "  Tests          : test, test-unit, test-bdd, test-e2e"
	@echo "  Qualité        : lint, format, audit, check-architecture"
	@echo "  Setup          : install-hooks, setup, migrate"
	@echo "  IaC            : make infra-help (voir Makefile.infra)"

# -----------------------------------------------------------------------------
# Développement
# -----------------------------------------------------------------------------
dev:
	cargo run -p kongruenz-monolith

build:
	cargo build --workspace --release

clean:
	cargo clean

# -----------------------------------------------------------------------------
# Tests
# -----------------------------------------------------------------------------
test: test-unit

test-unit:
	cargo test --workspace --lib --bins

test-bdd:
	cargo test --workspace --test 'bdd_*'

test-e2e:
	cargo test --workspace --test 'e2e_*'

# -----------------------------------------------------------------------------
# Qualité du code
# -----------------------------------------------------------------------------
lint:
	cargo clippy --workspace --all-targets -- -D warnings

format:
	cargo fmt --all

format-check:
	cargo fmt --all -- --check

audit:
	cargo audit

check-architecture:
	cargo deny check

pre-commit: format-check lint test-unit
	@echo "Pre-commit OK"

# -----------------------------------------------------------------------------
# Setup
# -----------------------------------------------------------------------------
install-hooks:
	bash scripts/install-hooks.sh

setup: install-hooks
	rustup component add rustfmt clippy
	cargo install cargo-audit cargo-deny

migrate:
	@echo "TODO: sqlx migrate run pour chaque module concerné"
