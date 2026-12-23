---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Big files in LFS (forge decision 0021)"
order: 25
added: 2026-12-23
---

Check the LFS store Worker ([forge/lfs_worker](../lfs_worker/README.md)) live, once Push Main has deployed it and Infra Apply has made its Access application and `forge-lfs.jimhillr.com` (then redeploy it, so it picks up the Access AUD). As Jim, fetch `luggage/docs/resources/schemars - Rust.pdf` (0.25 MB, already in the store) in a fresh clone that sets no `lfs.url`, so it comes through the `/jim` door; then add a manual-dispatch job on each forge that asks its CI for an OIDC token with audience `jimhillr-lfs` and fetches that object from `/ci` (job opts into the `lfs` egress set in [egress.toml](../ci/egress.toml)). Done when both jobs fetch it, Jim's browser sign-in reaches `/jim`, an unsigned request to `/ci` or `/jim` is refused, an upload with a CI token answers 403, `/readyz` answers 200, and the bucket's lock shows an indefinite rule.
