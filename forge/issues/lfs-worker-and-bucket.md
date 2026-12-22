---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Big files in LFS (forge decision 0021)"
order: 20
added: 2026-12-22
---

Run [`forge/lfs`](lfs-store-library.md) as a Cloudflare Worker at `lfs.jimhillr.com` with an R2 bucket bound to it, all through `infra` IaC ([forge decision 0021](../docs/decisions/0021-big-files-in-lfs-on-our-own-store.md) points 2, 4, 5, 6): bucket with object versioning and a bucket lock against deletes, Cloudflare Access for Jim (read and write), OIDC tokens from GitHub Actions and GitLab CI for reading (reuse the gate's OIDC checks), a read-only service binding for the gate, and the 8 GB cap in config. Serves /livez, /readyz, /startupz, /healthz, /infoz and /version.json like every deployed thing. Add `lfs.jimhillr.com` to a set in [egress.toml](../ci/egress.toml) for jobs that fetch LFS. Done when a CI job on each forge fetches a test object with its OIDC token and Jim's browser sign-in reaches it, and an unsigned request is refused.
