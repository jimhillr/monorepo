# Container images

Most of what we run is one Rust binary. When one has to run in a container
(a Cloudflare Container, a self-hosted seat on Flux), the image holds that
binary and as little else as possible, on a hardened base that someone
else keeps small and patched, and nothing used to build it (Jim,
2026-12-19):

> "Since most things are going to be just a binary running, we should use
> the smallest possible container base. Maybe find one that is hardened
> and kept tiny. When we design images, use multi step builds so that only
> the resulting required stuff is in the image and not any of the build
> tooling."

Why this base and how the bases compare:
[decision 0050](decisions/0050-container-images.md). The first image is
Bear Down's odds compute Container
([plan, PR 1727](https://github.com/jimhillr/monorepo/pull/1727)). The
checks that will enforce these rules are in
[standards/issues/container-images-check.md](../issues/container-images-check.md).

## The default image

A static Rust binary (musl, `rustls` on `aws-lc-rs`) built in a pinned
Rust image, copied alone onto Google's distroless `static` base, run as
its non-root user:

```dockerfile
# syntax=docker/dockerfile:1
# Build stage: the toolchain lives here and never ships (IMG-003).
FROM mirror.gcr.io/library/rust:1-alpine@sha256:<digest> AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked --bin <name>

# Run stage: the approved base, by digest (IMG-001, IMG-002).
FROM gcr.io/distroless/static-debian13:nonroot@sha256:<digest>
COPY --from=build /src/target/release/<name> /<name>
USER 65532:65532
ENTRYPOINT ["/<name>"]
```

- **The build stage** is the official Rust image on Alpine, which is musl
  already, so `cargo build` makes a static binary with no extra packages
  and no `--target`. Pull it through `mirror.gcr.io` (Google's cache of
  Docker Hub), not Docker Hub directly: Docker Hub answered our trial
  with `429 Too Many Requests` for anonymous pulls. Use BuildKit cache
  mounts or the forge's build cache for `~/.cargo/registry` and `target/`
  so CI doesn't rebuild every crate.
- **The run stage** is
  [`gcr.io/distroless/static-debian13:nonroot`](https://github.com/GoogleContainerTools/distroless):
  about 2 MB, no shell, no package manager, no libc. It holds what a
  static binary still needs: CA certificates (148 roots in our trial,
  read with `rustls-native-certs`), time zone data, `/etc/passwd` with
  user `nonroot` (65532) and `/tmp`. Apache-2.0, no account to pull,
  signed with cosign.
- **The release profile** strips symbols (`strip = true`) and may use
  `lto = true` and `codegen-units = 1`; the trial binary was 3.2 MB.

Our trial on 2026-12-19 (rustls 0.23 on aws-lc-rs, built as above): 11 MB
on disk and 2.1 MB compressed, ran as uid 65532, under `--read-only`,
offered the ML-KEM hybrid key exchange, and had no `/bin/sh` to run.

## Rules

| Rule | What it requires | Enforced by | Status |
| --- | --- | --- | --- |
| IMG-001 | **Approved base.** The last stage of every `Dockerfile` starts `FROM` a base this standard approves: `gcr.io/distroless/static-debian13:nonroot` for a static binary. The second seat, `cgr.dev/chainguard/static`, and the self-hosted seat, `scratch` with our own CA bundle (decision 0050), are used only when the default can't be pulled. Any other base (distroless `cc` for a binary that truly needs glibc, a language runtime) needs a decision in the owning project saying why a static binary can't do. | Review now; `chores containers --check` ([issue](../issues/container-images-check.md)) | In force by review |
| IMG-002 | **Pinned by digest.** Every `FROM`, build stages included, names a tag for people and a `@sha256:` digest for the machine. The directory holding each `Dockerfile` has a `docker` entry in `.github/dependabot.yml`, so base updates arrive as reviewed PRs that change the digest. Never `latest` alone, never a tag alone. | Review; `chores containers --check` and the SEC-006 Dependabot check | In force by review |
| IMG-003 | **Multi-stage, nothing from the build ships.** Code is compiled in an earlier stage. The last stage only `COPY --from=` the binary and any data files its project lists; it has no `RUN`, no `ADD` of a URL, no package manager, no compiler, no shell and no source. | Review; `chores containers --check` | In force by review |
| IMG-004 | **One static binary.** Rust is built for musl (`*-unknown-linux-musl`, which the Alpine Rust image is by default) with `strip = true`, for the architecture the host runs (`linux/amd64` for Cloudflare Containers). TLS is `rustls` on `aws-lc-rs` with roots read from the base's `/etc/ssl/certs` (security rule 6, post-quantum). | Review; the image check runs the binary's `--version` on the base | In force by review |
| IMG-005 | **Least privilege.** The image runs as user 65532 (`USER 65532:65532`), never root, needs no capabilities or setuid files, and works with a read-only root filesystem (writes go to `/tmp` or a mounted volume). It listens only on the one port its host routes. | Review; the image check runs it with `--read-only --user 65532` | In force by review |
| IMG-006 | **No secrets in images.** No secret goes in an `ARG`, `ENV`, `COPY` or layer. Secrets reach the container at run time from its host (a Worker binding or the platform's secret store). A build that needs one uses a BuildKit secret mount in a build stage. Every image directory has a `.dockerignore` that keeps out `target/`, `.env*` and `.git`. | Review; the secrets scan over the built image ([issue](../issues/container-images-check.md)) | In force by review |
| IMG-007 | **Built from `main` and says what it is.** Images that deploy are built only by Push Main CI/CD from a commit on `main`, tagged with the full commit SHA, and labeled `org.opencontainers.image.revision`, `.source` and `.created`. The binary reports its project, commit and build time (from `DEPLOY_*` build variables) the way `/version.json` does, and serves the health endpoints every deployed thing serves. | Review; deploy job | In force by review |
| IMG-008 | **Verified, inventoried and scanned.** CI verifies the base's signature (cosign, keyless, identity `keyless@distroless.iam.gserviceaccount.com`) before building, writes an SBOM and provenance (`docker buildx build --sbom=true --provenance=true`), checks the base's packages against `licenses.toml` and scans the image for known CVEs, on every image PR and weekly. A critical CVE in a base is fixed by the next digest bump, not waived. | `chores containers` ([issue](../issues/container-images-check.md)) | Not yet |
| IMG-009 | **Small.** An image is the base plus the binary plus listed data. Over 25 MB compressed needs a reason in its project's docs; the PR that adds or grows an image states its compressed size. | Review; `chores containers --check` reports sizes | In force by review |

## Adding an image

1. Write the `Dockerfile` and `.dockerignore` next to the crate that builds
   the binary, from the default above, with today's digests
   (`docker buildx imagetools inspect <image>:<tag>` prints them).
2. Add the directory's `docker` entry to `.github/dependabot.yml`.
3. Build it, run it with `--read-only`, and put its compressed size in the
   PR.
4. A new host for containers is a vendor decision in its own right
   ([cost/AGENTS.md](../../cost/AGENTS.md), the
   [vendor register](../../reliability/docs/vendors.md)); this standard
   covers only what goes in the image.

## The CI image

The shared CI image ([forge/ci/image](../../forge/ci/image/README.md)) is
a build environment that is never deployed, so it holds a toolchain on
Ubuntu and runs as root. Forge decision 0006's 2026-12-23 amendment lists
which rules it departs from and why; every other image follows the rules
above.
