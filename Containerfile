# Image de l'OS d'associé (story 4.5) : le binaire de la tranche `kongruenz-monolith`.
#
# Deux étapes, bases épinglées par empreinte (deploiement/versions.env : OS_CONSTRUCTEUR_IMAGE et
# OS_BASE_IMAGE, analysées par le plancher comme toute image) :
#   1. construction : Alpine 3.25, rustup-init vérifié par son empreinte (versions.env), chaîne Rust
#      de rust-toolchain.toml installée par rustup (qui vérifie chaque composant contre le manifeste
#      signé du canal), binaire statique musl, `--locked`. L'image officielle `rust:1.89-alpine`
#      n'est plus reconstruite depuis la sortie de 1.90 : 33 failles hautes ou critiques corrigeables
#      au 2026-12-12 (Trivy), d'où cette construction ;
#   2. image finale : distroless « static » non racine. Ni shell, ni gestionnaire de paquets, ni
#      bibliothèque C : le binaire seul, ses certificats et l'utilisateur 10001 du chart os-associe.
#
# Construite par harness/image-os.sh depuis les seuls fichiers suivis par git (aucune clé locale,
# aucun `target/` dans le contexte) ; le plancher l'analyse (Trivy) et en tire la nomenclature.
# Les arguments ont la valeur de versions.env : un défaut ici ne servirait qu'à dériver.
ARG OS_CONSTRUCTEUR_IMAGE
ARG OS_BASE_IMAGE

FROM ${OS_CONSTRUCTEUR_IMAGE} AS construction
ARG RUSTUP_VERSION
ARG RUSTUP_SHA256
ARG RUST_CANAL
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo PATH=/usr/local/cargo/bin:$PATH
# gcc et musl-dev (éditeur de liens, objets de démarrage de musl), versions épinglées du dépôt signé
# d'Alpine 3.25 (constatées le 2026-12-12) ; rustup-init comparé à l'empreinte de versions.env.
RUN apk add --no-cache gcc=15.2.0-r9 musl-dev=1.2.6-r7 \
 && wget -q -O /tmp/rustup-init "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/x86_64-unknown-linux-musl/rustup-init" \
 && echo "${RUSTUP_SHA256}  /tmp/rustup-init" | sha256sum -c - \
 && chmod 0755 /tmp/rustup-init \
 && /tmp/rustup-init -y -q --no-modify-path --profile minimal --default-toolchain "${RUST_CANAL}" \
 && rm /tmp/rustup-init \
 && rustc --version | grep -q "^rustc ${RUST_CANAL}\."
# rust-toolchain.toml n'est pas copié : il demanderait clippy et rustfmt ; son canal est passé par
# harness/image-os.sh (RUST_CANAL) et vérifié ci-dessus.
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY modules modules
COPY apps apps
COPY docs/contrat/schemas docs/contrat/schemas
ENV CARGO_TERM_COLOR=never
ARG CARGO_BUILD_JOBS=4
# Le cache de `target` sert à toutes les branches et cargo juge la fraîcheur à la date des fichiers :
# sans `touch`, un crate compilé depuis une autre branche, à une date plus récente, resterait en place
# (constaté le 2026-12-27, E1.1). Les crates du dépôt se recompilent donc toujours, pas les dépendances.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    find crates modules apps docs -type f -exec touch {} + \
 && cargo build --release --locked -p kongruenz-monolith \
 && install -D -m 0555 target/release/kongruenz-monolith /sortie/kongruenz-monolith

FROM ${OS_BASE_IMAGE}
COPY --from=construction /sortie/kongruenz-monolith /kongruenz-monolith
# Utilisateur et groupe du chart os-associe (securite.utilisateur) ; jamais racine.
USER 10001:10001
# Écoute sur toutes les interfaces du pod (défaut du binaire : 127.0.0.1:8080).
ENV KZ_ECOUTE=0.0.0.0:8080
EXPOSE 8080
ENTRYPOINT ["/kongruenz-monolith"]
