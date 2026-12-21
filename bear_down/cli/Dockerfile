# syntax=docker/dockerfile:1
# Bear Down's odds Container: `bear_down compute serve` and nothing else
# (decision 0019 point 7; plan docs/plans/2026-12-odds-compute-on-final.md;
# image rules in standards/docs/containers.md). Build from the repository
# root, so the workspace and its path dependencies are in the context:
#
#   docker buildx build --platform linux/amd64 -f bear_down/cli/Dockerfile .
#
# Dockerfile.dockerignore beside this file keeps the context to those
# folders (IMG-006).

# Build stage: the toolchain lives here and never ships (IMG-003). Alpine's
# Rust image is musl already, so the binary is static (IMG-004).
FROM mirror.gcr.io/library/rust:1-alpine@sha256:1906bb6dd3d6de828a5b0707f06fb35c1f1de4e79c3bceb0193df54e7caa6d32 AS build
# What the binary reports on /infoz; Push Main CI/CD sets them (IMG-007).
ARG DEPLOY_COMMIT
ARG DEPLOY_TIME
ENV DEPLOY_COMMIT=${DEPLOY_COMMIT} DEPLOY_TIME=${DEPLOY_TIME} CARGO_PROFILE_RELEASE_STRIP=true
WORKDIR /src
COPY . .
WORKDIR /src/bear_down
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/bear_down/target \
    cargo build --release --locked -p bear_down_cli --bin bear_down \
    && cp target/release/bear_down /bear_down

# Run stage: the approved base, by digest (IMG-001, IMG-002), as its
# non-root user (IMG-005). Only the binary ships.
FROM gcr.io/distroless/static-debian13:nonroot@sha256:8ce6dd87e9823c5b48dcfb2c8604714ccb351ce59607327bcc4957448da279b5
COPY --from=build /bear_down /bear_down
USER 65532:65532
EXPOSE 8080
ENTRYPOINT ["/bear_down", "compute", "serve"]
