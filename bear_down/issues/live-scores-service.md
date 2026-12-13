---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Real time / Phase 2: Live scores"
order: 20
added: 2026-12-06
---

Ship Bear Down's live scoreboard Worker from the [plan](../docs/plans/2026-12-real-time.md) ([decision 0015](../docs/decisions/0015-live-data-apart-from-the-simulation.md)).

Done (2026-12-12): the Worker in [bear_down/live](../live/README.md) (the `Scoreboard` Durable Object polling on alarms only in game windows, the `Source` trait, the [`bear-down-live/1` format](../docs/live-format.md), `GET /live/scoreboard.json`, the finals cross-check, the 30,000-a-day cap, health endpoints and `/version.json`) and its BALLDONTLIE adapter. Jim signed off BALLDONTLIE's free plan on 2026-12-12 after the survey of vendors' own terms; ESPN and NFL.com are out because their terms forbid our use. The Worker is not deployed (its `deploy` task says why).

Deployed (2026-12-13), with its `bear-down-live.jimhillr.com` host in infra's `zones.rs`, the page showing the scores (BEAR-015) and a human task for Jim's key ([runbook](../../standards/docs/runbooks/add-balldontlie-key.md)). Shipped fast for NFL Sunday, so these follow-ups were left, in order:

1. **Prove the adapter.** Replace `live/fixtures/balldontlie-games.json`, written by hand from the docs, with a recorded reply from a game day, and check the `status` text for halftime, overtime and delays against it.
2. **Load eval.** A `load` eval with oha against `wrangler dev --var SOURCE:fixture` (performance rules, PERF-201: never against anything Cloudflare runs), the first one in the repo, so it may need the `evals` CLI to learn the kind.
3. **Isolation and schedules.** `bear_down/docs/isolation.md` naming the shared Cloudflare account and `jimhillr.com` zone ([write-isolation-guide](write-isolation-guide.md)), and the Durable Object's alarms in the scheduled-process inventory (`chores schedules` reads only Cron Triggers today, so add a reader or a doc, SCH-004).
4. **Zone rate limiting.** A rate limiting rule for `bear-down-live.jimhillr.com` in infra, so a flood is stopped before it spends the account's 100,000 Worker requests a day (the Worker's own 30,000 cap only protects the vendor's quota).
5. **Off workers.dev.** Move `DEPLOY_URL`, the `live-scoreboard-answers` eval and the threat model's `live` surface to `bear-down-live.jimhillr.com` and set `workers_dev = false` ([plan](../../infra/docs/plans/2026-12-workers-dev-off.md)).
