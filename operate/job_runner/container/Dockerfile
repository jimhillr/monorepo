# syntax=docker/dockerfile:1
# The job runner's Container: `job-runner serve` and nothing else
# (operate/docs/plans/2026-12-off-github-actions.md, Linux steps; image rules in
# standards/docs/containers.md). No git binary and no shell: the checkout is
# Rust (gitoxide). A step that needs a tool (gitleaks, OpenTofu) adds that
# one static binary here with a COPY --from of its own pinned image.
# Build from operate/job_runner, so the Worker crate's step allow-list is
# in the context:
#
#   docker buildx build --platform linux/amd64 -f container/Dockerfile .
#
# Dockerfile.dockerignore beside this file keeps the context to the two
# crates' sources (IMG-006).

# Build stage: the toolchain lives here and never ships (IMG-003). Alpine's
# Rust image is musl already, so the binary is static (IMG-004).
FROM mirror.gcr.io/library/rust:1-alpine@sha256:1906bb6dd3d6de828a5b0707f06fb35c1f1de4e79c3bceb0193df54e7caa6d32 AS build
# What the binary reports on /infoz; Push Main CI/CD sets them (IMG-007).
ARG DEPLOY_COMMIT
ARG DEPLOY_TIME
ENV DEPLOY_COMMIT=${DEPLOY_COMMIT} DEPLOY_TIME=${DEPLOY_TIME}
WORKDIR /src
COPY . .
WORKDIR /src/container
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/container/target \
    cargo build --release --locked --bin job-runner \
    && cp target/release/job-runner /job-runner

# Run stage: the approved base, by digest (IMG-001, IMG-002), as its
# non-root user (IMG-005). Only the binary ships; checkouts go to /tmp.
FROM gcr.io/distroless/static-debian13:nonroot@sha256:8ce6dd87e9823c5b48dcfb2c8604714ccb351ce59607327bcc4957448da279b5
COPY --from=build /job-runner /job-runner
USER 65532:65532
EXPOSE 8080
ENTRYPOINT ["/job-runner", "serve"]
