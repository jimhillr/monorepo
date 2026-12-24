---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 20
added: 2026-12-24
---

Phase 2 of [deploy decision 0004](../docs/decisions/0004-deploy-deliver-distribute.md), items 3, 4 and 7, after the spike. Split `deploy` in `standards/tasks/cloudflare-worker.toml` and `cloudflare-worker-assets.toml` into `deploy` (apply expand-only migrations, `wrangler versions upload`, put the version in the deployment at 0%, run the smoke checks and the `/version.json` check against it through a version override) and `deliver` (`wrangler versions deploy <new>@100% <old>@0% -y`, the `switch` strategy). Push Main and Weekly CD run both, back to back. A failed deploy check drops the candidate and fails the job without touching what customers get. A Worker's first ever deploy, and a change that migrates a Durable Object class, still use `wrangler deploy`. Needs the migration lint of [zero-downtime checks](../docs/issues/deploy-phase-1-zdd-checks.md) first, since two versions now share one database on every landing. Done when a build that fails its smoke check on a sandbox Worker never serves a request, and every Worker's deploy job shows the two steps.
