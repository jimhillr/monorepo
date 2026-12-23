---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Private GitHub / Phase 4: runner seats behind one port"
order: 47
added: 2026-12-23
---

Serve the shared CI image (`forge/ci/image`) from a registry we own, so our own runner seats don't pull it from a forge ([forge decision 0006](../docs/decisions/0006-prebuilt-ci-tools.md), 2026-12-23 amendment point 6; Jim uses GitHub only as a forge, 2026-12-06). GHCR stays only as long as PR checks run on GitHub Actions, and GitLab's jobs use GitLab's registry.

1. **The store:** an OCI registry on Workers and R2, made through `infra`, with pushes only from a minted, short-lived token and pulls read-only (start by evaluating Cloudflare's own [serverless-registry](https://github.com/cloudflare/serverless-registry) design, next to the LFS store on R2 from [forge decision 0021](../docs/decisions/0021-big-files-in-lfs-on-our-own-store.md)). It holds the CI image and nothing else at first; a cleanup keeps the last two versions.
2. **The seats:** the Containers CI seat ([private-github-containers-seat](private-github-containers-seat.md)) pushes the same Dockerfile to Cloudflare's registry with `wrangler containers push`, since Containers run images from there; a self-hosted Flux seat pulls from the R2 registry.
3. **Retire GHCR** for the image (delete `tools-ci-image.yml` and the package) once no Actions job pulls it.

Cost: R2 storage for two ~0.65 GB versions is about 1.3 GB, inside R2's 10 GB free storage, and R2 has no egress fees; check `standards/radar/limits.toml` for the R2 rows before building. Done when a runner seat that isn't a forge's starts from the image pulled from our own store.
