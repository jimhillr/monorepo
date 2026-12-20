---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 31
added: 2026-12-19
---

Move `infra-drift.yml` (weekly OpenTofu drift check) to the job engine ([plan](../docs/plans/2026-12-off-github-actions.md)). Needs OpenTofu, so it runs as a Cloudflare Container step (Jim chose this 2026-12-20) with a read-only plan credential from secret management for each run. This replaces the forge-runner dispatch in [deploy phase 3 tofu dispatch](../../deploy/docs/issues/deploy-phase-3-tofu-dispatch.md) for drift. Done when the weekly drift report comes from the engine and the workflow is deleted.
