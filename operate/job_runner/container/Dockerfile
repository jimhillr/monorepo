# syntax=docker/dockerfile:1
# The job runner's Container: `job-runner serve` and nothing else
# (operate/docs/plans/2026-12-off-github-actions.md, Linux steps; image rules in
# standards/docs/containers.md). No git binary and no shell: the checkout is
# Rust (gitoxide). A step that needs a tool (zizmor, gitleaks and
# OpenTofu today) adds that one static binary here, from its own build stage or
# a COPY --from of its own pinned image.
# Build from the repository's root, so the Worker crate's step allow-list and
# infra's plan rules, the evals command and the sites' live tests are in the
# context:
#
#   docker buildx build --platform linux/amd64 -f operate/job_runner/container/Dockerfile .
#
# Dockerfile.dockerignore beside this file keeps the context to those
# projects' sources (IMG-006).

# Build stage: the toolchain lives here and never ships (IMG-003). Alpine's
# Rust image is musl already, so the binary is static (IMG-004).
FROM mirror.gcr.io/library/rust:1-alpine@sha256:b5a0944c89aab9e67dfe03ffeb9accbd9fc4841c15e4c852ba85862add6bcff6 AS build
# What the binary reports on /infoz; Push Main CI/CD sets them (IMG-007).
ARG DEPLOY_COMMIT
ARG DEPLOY_TIME
ENV DEPLOY_COMMIT=${DEPLOY_COMMIT} DEPLOY_TIME=${DEPLOY_TIME}
WORKDIR /src
COPY . .
WORKDIR /src/operate/job_runner/container
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/operate/job_runner/container/target \
    cargo build --release --locked --bin job-runner \
    && cp target/release/job-runner /job-runner

# The two eval steps' tool: the evals command from the same commit, so it
# reads the evals.toml format main has (mise.toml redeploys on a change).
# Its own registry cache: this stage builds beside the first one, and two
# cargos unpacking into one cache break each other.
FROM mirror.gcr.io/library/rust:1-alpine@sha256:b5a0944c89aab9e67dfe03ffeb9accbd9fc4841c15e4c852ba85862add6bcff6 AS evals
WORKDIR /src
COPY evals evals
WORKDIR /src/evals
RUN --mount=type=cache,id=evals-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/evals/target \
    cargo build --release --locked --bin evals \
    && install -m 0755 -s target/release/evals /evals

# The live checks' other programs: each site's Rust live tests (its
# LIVE_TESTS_DIR in mise.toml), built from the same commit and named after
# their folder, as `evals observe --live-tests` looks them up. A test in
# src/evals/tests.rs fails when a site's are missing here. Cargo says where it
# put the program; when it built none, install has nothing to copy and fails.
FROM mirror.gcr.io/library/rust:1-alpine@sha256:b5a0944c89aab9e67dfe03ffeb9accbd9fc4841c15e4c852ba85862add6bcff6 AS live-tests
WORKDIR /src
COPY auth_sdk/edge_flags auth_sdk/edge_flags
COPY design_system/Cargo.toml design_system/Cargo.toml
COPY design_system/copyright design_system/copyright
COPY jimhillr jimhillr
COPY psy_ents psy_ents
ENV CARGO_TARGET_DIR=/target
RUN --mount=type=cache,id=live-tests-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=live-tests-target,target=/target \
    for crate in jimhillr/www psy_ents/site; do \
        program=$(cargo test --manifest-path "$crate/Cargo.toml" --release --locked --test live --no-run \
            --message-format=json-render-diagnostics \
            | sed -n 's|.*"executable":"\([^"]*/live-[^"]*\)".*|\1|p') \
        && install -D -m 0755 -s "$program" "/live-tests/$(echo "$crate" | tr / -)" || exit 1; \
    done

# The zizmor step's tool: the static musl binary its makers publish on PyPI,
# pinned by checksum. Their container image holds a glibc binary, which
# distroless static can't run, and compiling the crate adds minutes to every
# deploy. The version is the one standards/scripts/workflows-check.sh pins
# (a test in src/zizmor.rs compares them); a bump changes both lines of the
# ADD and that script. The stage only unzips, with the toolchain image above.
FROM mirror.gcr.io/library/rust:1-alpine@sha256:b5a0944c89aab9e67dfe03ffeb9accbd9fc4841c15e4c852ba85862add6bcff6 AS zizmor
ADD --checksum=sha256:05d49c0ba1ba20531b1abe24d839dac3a6d5600d81944547015195d7cfccf336 \
    https://files.pythonhosted.org/packages/da/a7/de6527426732bf3bb701fdbddb31e124dec00b861b98a9f5d39d0c735c9a/zizmor-1.33.1-py3-none-musllinux_1_2_x86_64.whl /zizmor.zip
RUN unzip -p /zizmor.zip 'zizmor-*.data/scripts/zizmor' > /zizmor && chmod 0755 /zizmor

# The secrets scan's tool: gitleaks' own static binary, pinned by checksum. The
# version is the one standards/scripts/secrets-check.sh pins (a test in
# src/gitleaks/tests.rs compares them); a bump changes both lines of the ADD,
# from the release's checksums file, and that script. The stage only unpacks.
FROM mirror.gcr.io/library/rust:1-alpine@sha256:1906bb6dd3d6de828a5b0707f06fb35c1f1de4e79c3bceb0193df54e7caa6d32 AS gitleaks
ADD --checksum=sha256:551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb \
    https://github.com/gitleaks/gitleaks/releases/download/v8.30.1/gitleaks_8.30.1_linux_x64.tar.gz /gitleaks.tar.gz
RUN mkdir /unpacked && tar -xzf /gitleaks.tar.gz -C /unpacked gitleaks && install -m 0755 /unpacked/gitleaks /gitleaks

# The infra drift step's tool: OpenTofu's own static binary, pinned by
# checksum. The version is the one infra/mise.toml pins (a test in
# src/infra_drift/tests.rs compares them); a bump changes both lines of the ADD, from
# the release's SHA256SUMS. The stage only unpacks.
FROM mirror.gcr.io/library/rust:1-alpine@sha256:b5a0944c89aab9e67dfe03ffeb9accbd9fc4841c15e4c852ba85862add6bcff6 AS tofu
ADD --checksum=sha256:f606b6117ee03177374806d56d580bde7b512aff69f86d2b9f3148dced4ca375 \
    https://github.com/opentofu/opentofu/releases/download/v1.13.10/tofu_1.13.10_linux_amd64.tar.gz /tofu.tar.gz
RUN mkdir /unpacked && tar -xzf /tofu.tar.gz -C /unpacked tofu && install -m 0755 /unpacked/tofu /tofu

# Run stage: the approved base, by digest (IMG-001, IMG-002), as its
# non-root user (IMG-005). Only the binaries ship; checkouts go to /tmp.
FROM gcr.io/distroless/static-debian13:nonroot@sha256:8ce6dd87e9823c5b48dcfb2c8604714ccb351ce59607327bcc4957448da279b5
COPY --from=build /job-runner /job-runner
COPY --from=evals /evals /evals
COPY --from=live-tests /live-tests /live-tests
COPY --from=zizmor /zizmor /zizmor
COPY --from=gitleaks /gitleaks /gitleaks
COPY --from=tofu /tofu /tofu
USER 65532:65532
EXPOSE 8080
ENTRYPOINT ["/job-runner", "serve"]
