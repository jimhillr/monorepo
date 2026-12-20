---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-03
---

Add lightweight last-run and decision-count reporting to [`forge/reviewer`](../../reviewer/README.md) so humans and agents can inspect reviewer health and recent decisions without digging into 3-day Cloudflare dashboard logs (mirroring [merger-health-shows-last-run.md](merger-health-shows-last-run.md), [deploy decision 0002](../../../deploy/docs/decisions/0002-status-endpoints.md), and [forge roadmap](../roadmap.md)).

1. **Persist lightweight last-run state (Workers Free):** Track mode (`dry_run` vs `live`), last webhook/sweep timestamp, last outcome, and rolling decision counts (`dry_run_approve`, `approved`, `skip`, `deferred`, `error`) in a free-tier store readable by `fetch` (for example, a one-row SQLite Durable Object on Workers Free, matching `forge/merger` and `secrets/service`).
2. **Standard status endpoints (`/healthz`, `/readyz`, `/livez`, `/startupz`, `/infoz`):** Replace the constant `GET /health` in [`forge/reviewer/src/glue.rs`](../../reviewer/src/glue.rs) with [deploy decision 0002](../../../deploy/docs/decisions/0002-status-endpoints.md) endpoints: report secret presence (present/missing only, never values), mode, last-run timestamp, and decision counts on `/healthz`, and return `warn`/`fail` when recent runs error or sweeps go stale.
3. **Surface in `pane` and `telemetry`:** Emit lightweight reviewer decision summaries to `telemetry` and expose `forge/reviewer` health and recent decisions in `pane` so operators and agents can inspect reviewer behavior directly.
