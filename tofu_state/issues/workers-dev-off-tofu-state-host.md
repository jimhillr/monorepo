---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 3: move holders to the new hosts"
order: 80
added: 2026-12-12
---

Move the OpenTofu state Worker to `https://tofu-state.jimhillr.com` once infra phase 2 lands: `TOFU_STATE_ORIGIN` (set by the Infra Mint workflow; ask Jim to run it and add a human task if the workflow needs a change), the evals and threat model here, and the `github-variable-tofu-state-origin` entry in `standards/settings.toml`. Check an infra plan reads state from the new origin before the old one goes. [Plan](../../infra/docs/plans/2026-12-workers-dev-off.md).
