---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 20
added: 2026-12-24
---

Phase 2 of [deploy decision 0004](../docs/decisions/0004-deploy-deliver-distribute.md), items 3, 4 and 7, after the spike. Split `deploy` in `standards/tasks/cloudflare-worker.toml` and `cloudflare-worker-assets.toml` into `deploy` (apply expand-only migrations, `wrangler versions upload`, put the version in the deployment at 0%, run the smoke checks and the `/version.json` check against it through a version override) and `deliver` (`wrangler versions deploy <new>@100% <old>@0% -y`, the `switch` strategy). Push Main and Weekly CD run both, back to back. A failed deploy check drops the candidate and fails the job without touching what customers get. A Worker's first ever deploy, and a change that migrates a Durable Object class, still use `wrangler deploy`. From the [trial of Worker versions](../docs/research/2026-12-worker-versions-trial.md): the override can still reach the old version for a moment, so a check reads which version answered and asks again; and 3 of 30 plain requests failed right after an upload, unexplained, so watch plain requests during the first uploads. Needs the migration lint of [zero-downtime checks](../docs/issues/deploy-phase-1-zdd-checks.md) first, since two versions now share one database on every landing. Done when a build that fails its smoke check on a sandbox Worker never serves a request, and every Worker's deploy job shows the two steps.
