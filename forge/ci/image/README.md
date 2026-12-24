# jimhillr-ci: the shared CI image

One pinned image that CI jobs on either forge, the runner seats behind the
job engine and anyone checking a change by hand can all start from, so a
job installs nothing before it works and every place runs the same tools
([forge decision 0006](../../docs/decisions/0006-prebuilt-ci-tools.md),
point 3 and its 2026-12-23 amendment).

| Piece | Version | Pinned by |
| --- | --- | --- |
| Ubuntu | 24.04 (glibc 2.39, as GitHub's `ubuntu-24.04` runner) | image digest in `Dockerfile` |
| OS packages | `ca-certificates curl git jq python3 build-essential pkg-config libssl-dev sudo xz-utils unzip`, the list `checks.yml` installs in every job today | the base digest's archive on build day |
| mise | `MISE_VERSION` in `Dockerfile` | sha256 from its release's `SHASUMS256.txt` |
| rustup | `RUSTUP_VERSION` in `Dockerfile` | sha256 from its archive's `rustup-init.sha256` |
| Rust | stable with rustfmt, clippy and `wasm32-unknown-unknown` | [`tools.toml`](tools.toml), the stable of build day |
| Node, wrangler | 24, 4 | [`tools.toml`](tools.toml) |

`tools.toml` here becomes mise's system config (`/etc/mise/config.toml`;
not named `mise.toml`, which would make this folder a project), so a
project whose own `mise.toml` asks for the same versions finds them
installed, and one that adds a tool (Dioxus `dx`, OpenTofu) installs only
that. Tools live under `/opt` (`MISE_DATA_DIR=/opt/mise`,
`RUSTUP_HOME=/opt/rustup`, `CARGO_HOME=/opt/cargo`), so a job must not point
`CARGO_HOME` or `MISE_DATA_DIR` at its own cache folder, or it hides them.

The shared CLIs (`chores`, `risk`, `cost`) are **not** in the image: they
change several times a day, and jobs fetch them by attestation in seconds
(the decision's amendment says why).

## Where it is published

`.github/workflows/tools-ci-image.yml` builds it on main whenever this
folder changes, checks the tools answer from a project folder with no
network, and publishes `ghcr.io/jimhillr/jimhillr-ci:<key>` with BuildKit's
SBOM and provenance and a GitHub attestation. The key is
`git rev-parse HEAD:forge/ci/image`, so the same folder never builds twice.
The run's summary prints the `image:key@sha256:...` reference to pin.

The attestation is stored on GitHub, not in the registry. Check it before
pinning a digest:

```sh
gh attestation verify oci://ghcr.io/jimhillr/jimhillr-ci@sha256:... \
  --repo jimhillr/monorepo --source-ref refs/heads/main --deny-self-hosted-runners \
  --cert-identity https://github.com/jimhillr/monorepo/.github/workflows/tools-ci-image.yml@refs/heads/main
```

Jobs use it by digest, never by tag. Switching `checks.yml`, the GitHub
workflows and the hooks over is
[ci-shared-container-image](../../issues/ci-shared-container-image.md).

## Changing it

- **A tool version:** edit `tools.toml` or the `ARG` pins in `Dockerfile`
  (new sha256 from the release's checksum file), open a PR. The image
  rebuilds when it lands; then bump the digest the jobs pin.
- **The base:** Dependabot's `docker` entry for `/forge/ci/image` opens the
  digest bump weekly (after its 7-day cooldown).
- **An OS package:** only one that several projects' checks need. A
  project-only tool belongs in that project's `mise.toml`.

## Build and use it locally

```sh
docker buildx build --platform linux/amd64 -f forge/ci/image/Dockerfile \
  -t jimhillr-ci forge/ci/image
# Run one project's checks in it, from the repository root:
docker run --rm -e MISE_TRUSTED_CONFIG_PATHS=/src -v "$PWD:/src" \
  -w /src/risk jimhillr-ci mise run ci
```

In a Claude Code sandbox the build needs the session's proxy and CA: build
a local base from the same Ubuntu digest that adds the CA bundle (and
switches apt to https), pass it with `--build-context
'<the FROM reference>=docker-image://<local base>'`, and build with
`--network host` and the `HTTPS_PROXY` build argument. Sandboxes can't
reach `tuf-repo-cdn.sigstore.dev`, so that local base also sets
`MISE_NPM_PROVENANCE=false`; CI keeps npm provenance checks on.
