# syntax=docker/dockerfile:1
# jimhillr-ci: the one environment every CI job, runner seat and hook can
# share (forge decision 0006 point 3 and its 2026-12-23 amendment;
# forge/ci/image/README.md). Ubuntu 24.04 with the OS packages our checks
# need, a pinned mise, and the Rust, Node and wrangler versions most projects
# ask for, installed ahead of time so no job runs apt-get, the mise installer
# or rustup. Build from the repository root:
#
#   docker buildx build --platform linux/amd64 -f forge/ci/image/Dockerfile forge/ci/image
#
# This is a build environment, not something we deploy, so it is the one
# image the container standard's IMG-001, IMG-003 and IMG-005 don't fit:
# the toolchain is the point of it, and CI jobs run as root (the amendment
# says why). It still follows IMG-002 (pinned by digest), IMG-006 (no
# secrets), IMG-007 (built from main, labeled) and IMG-008 (SBOM and
# provenance).

# Ubuntu 24.04 (glibc 2.39) as GitHub's ubuntu-24.04 runner and checks.yml
# use today; Dioxus dx needs glibc 2.39. Pulled through Google's Docker Hub
# cache (standards/docs/containers.md).
FROM mirror.gcr.io/library/ubuntu:24.04@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b

# mise is pinned by version and sha256 (the musl build, from its GitHub
# release's SHASUMS256.txt), never `curl | sh` from mise.run.
ARG MISE_VERSION=v2026.11.14
ARG MISE_SHA256=3b2dbc7011bfd96c4b1160db2bca9f0937f226cc61ae5beddfd1fec536e81b2a
# rustup, which mise drives for the `rust` tool, pinned the same way (its
# archive's rustup-init.sha256), instead of mise fetching sh.rustup.rs.
ARG RUSTUP_VERSION=1.29.4
ARG RUSTUP_SHA256=dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13

ENV DEBIAN_FRONTEND=noninteractive \
    LANG=C.UTF-8 \
    MISE_DATA_DIR=/opt/mise \
    MISE_CACHE_DIR=/opt/mise/cache \
    MISE_SYSTEM_CONFIG_FILE=/etc/mise/config.toml \
    MISE_YES=1 \
    RUSTUP_HOME=/opt/rustup \
    CARGO_HOME=/opt/cargo \
    PATH=/opt/mise/shims:/opt/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin \
    DO_NOT_TRACK=1 \
    DISABLE_TELEMETRY=1 \
    WRANGLER_SEND_METRICS=false

# The packages checks.yml installs in every job today. python3 stays only
# while standards/scripts/resources.sh needs it (forge-port-ci-python-to-rust).
RUN apt-get update -qq -o Acquire::Retries=5 \
    && apt-get install -y -qq --no-install-recommends -o Acquire::Retries=5 \
       ca-certificates curl git jq python3 build-essential pkg-config libssl-dev sudo xz-utils unzip \
    && rm -rf /var/lib/apt/lists/*

RUN curl -fsSL -o /usr/local/bin/mise \
       "https://github.com/jdx/mise/releases/download/${MISE_VERSION}/mise-${MISE_VERSION}-linux-x64-musl" \
    && echo "${MISE_SHA256}  /usr/local/bin/mise" | sha256sum -c - \
    && chmod 0755 /usr/local/bin/mise

RUN curl -fsSL -o /tmp/rustup-init \
       "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/x86_64-unknown-linux-gnu/rustup-init" \
    && echo "${RUSTUP_SHA256}  /tmp/rustup-init" | sha256sum -c - \
    && chmod 0755 /tmp/rustup-init \
    && /tmp/rustup-init -y -q --no-modify-path --profile minimal --default-toolchain none \
    && rm /tmp/rustup-init

COPY tools.toml /etc/mise/config.toml

# Install the tools, then check each one answers. The caches go: a job
# downloads nothing these versions need, and the image stays smaller.
RUN mise install \
    && cargo --version && cargo clippy --version && cargo fmt --version \
    && rustup target list --installed | grep -qx wasm32-unknown-unknown \
    && node --version && wrangler --version \
    && rm -rf /opt/mise/cache /opt/cargo/registry /root/.npm /tmp/*

WORKDIR /src
