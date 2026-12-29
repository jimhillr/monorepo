---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Runway bar / Phase 4: the health API"
order: 41
added: 2026-12-23
---

Refresh the report each product's `GET /v1/health` answers from once a day, from the job engine, with the capacity meters in it. Every deploy already hands the product's API a fresh report ([cost/docs/health.md](../../cost/docs/health.md#how-it-reaches-each-app)), but it has two gaps: an API that hasn't deployed for 3 days makes the bar gray, and the report has no capacity meters, so the bar can't warn that an app is near a free limit.

**Not a daily deploy from GitHub Actions.** Scheduled work runs on the job engine, not in a forge ([decision 0003](../docs/decisions/0003-job-engine.md)), and redeploying every app each day would fill GitHub's job queue to change one small value.

**Start when** an app is about to show the bar to more than previewers.

1. Run `cost health` on the engine after the daily usage and billing checks. `cost_model` does no I/O, so embed `standards/money/` and each `docs/cost.toml` at build time (with `affected-by` lines, so a ledger change redeploys the Worker), and read the engine's own `billing-check` report, version 1, instead of JSON Lines. The suite's runway needs no git history: only the split between products counts merged PRs. A daily GitHub job wrote these reports until 2026-12-29, but nothing read them.
2. The engine writes each product's report into that product's own storage. That is a new write permission, so it needs Jim's approval ([iam/AGENTS.md](../../iam/AGENTS.md)).
3. The product's API answers from it, and falls back to the report its last deploy brought (`HEALTH_REPORT`). The product never calls the engine ([planes](../../standards/docs/planes.md)).

Done when a product left alone for 4 days still shows its level, and `as_of` from its live `/v1/health` is under 26 hours old. [Design](../../design_system/docs/decisions/0004-runway-bar-and-graceful-degradation.md), [plan](../../design_system/docs/plans/2026-12-runway-bar-and-degradation.md).
