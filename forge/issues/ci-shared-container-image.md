---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Private GitHub / Phase 2: cheaper CI"
order: 30
added: 2026-12-17
---

Switch CI jobs onto the shared `jimhillr-ci` image, so GitLab's checks.yml, GitHub Actions and local hooks share one environment with zero per-job apt-get, mise installer or rustup downloads, which also ends the Ubuntu mirror flakes.

Done 2026-12-23: the image itself. `forge/ci/image/` ([README](../ci/image/README.md)) holds the Dockerfile (Ubuntu 24.04 by digest, the apt packages checks.yml installs, mise and rustup pinned by sha256, Rust stable with clippy, rustfmt and wasm32, Node 24, wrangler 4) and `tools-ci-image.yml` builds it on main and publishes `ghcr.io/jimhillr/jimhillr-ci:<tree of forge/ci/image>` with SBOM, provenance and an attestation ([forge decision 0006](../docs/decisions/0006-prebuilt-ci-tools.md), 2026-12-23 amendment, which also says why the shared CLIs stay out of it and which container rules it departs from). This folds in the old `forge/docs/issues/ci-speed-phase-2-ci-image.md`.

Left, in order:

1. **Check the first publish.** After the image's PR lands, read the Tools CI image run on main: it built, `Check the image` passed, and the package `jimhillr-ci` is public (a package published from a public repository should inherit its visibility; if not, make it public as a package setting through `infra`). Record its digest.
2. **Pin it.** Add the image and its digest to `forge/ci/tools.lock` (decision 0006 point 6) so jobs read the digest from one reviewed place.
3. **GitHub:** run the read-only jobs of `mise-projects.yml` and `pull-request-ci.yml` in it (`container: image@digest`), drop `jdx/mise-action`'s installs where the image already has the tools, and measure job setup time before and after with `chores forge minutes`. Jobs that hold write keys (deploys, Infra) switch only after the image is pinned in `tools.lock`.
4. **GitLab:** publish the same Dockerfile to GitLab's own Container Registry from a job on main (each forge pulls only from itself, decision 0006), then switch every job in `forge/ci/gitlab/checks.yml` and the generated project jobs to it: no apt-get, mise installer or rustup; drop the per-job `CARGO_HOME` and `MISE_DATA_DIR` cache folders that would hide the image's tools; the audit's `.cache` upload and download go away (about 50 s per audit job, measured on !74 and !63).
5. **Hooks and sessions:** document `docker run ... jimhillr-ci mise run ci` as the way to reproduce a CI failure locally (standards/docs/mise.md), and have our own runner seats start from the same Dockerfile published to our own store ([ci-image-own-registry](ci-image-own-registry.md)).

Done when every PR check job on both forges starts from the pinned image and none runs apt-get, the mise installer or rustup.
