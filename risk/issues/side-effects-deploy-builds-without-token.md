---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

Deploys build Rust with the Cloudflare token in the environment: `standards/tasks/cloudflare-worker.toml` runs `wrangler deploy` without `--no-build`, so each Worker's `[build] command = "worker-build --release"` runs every dependency's build.rs and proc macros while CLOUDFLARE_API_TOKEN is set (the `mise run deploy` step of .github/workflows/mise-projects.yml). Build in a step with no secrets (`mise run release`), deploy with `wrangler deploy --no-build`, and check the other shared deploy tasks the same way. Done when no step that holds a deploy secret compiles Rust. Layer 3 of the [side-effect guards plan](../docs/plans/2026-12-side-effect-guards.md#layer-3-build-time-code-cant-reach-secrets-deploy-split-sandbox); worth doing whatever Jim decides on the rest.
