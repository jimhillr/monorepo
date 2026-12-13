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

Left, in order:

1. **Deploy it.** Give it its `jimhillr.com` host first or with it ([issue](workers-dev-off-live-host.md)), so a rate limiting rule on the zone protects the account's request allowance. Then remove the `deploy` override in `live/mise.toml`, set `DEPLOY_URL`, and add a `load` eval (oha against `wrangler dev --var SOURCE:fixture`, PERF rules), `docs/isolation.md`, the Durable Object alarms in the schedule inventory (`standards/docs/scheduled-tasks/`) and the Worker secret in `docs/threat.toml`.
2. **The key.** In the same PR, a human task and runbook (`chores new-human-task`) for Jim to make a free BALLDONTLIE account and paste its key straight into the deployed Worker's `BALLDONTLIE_API_KEY` secret, with its `standards/settings.toml` entry and row in `standards/docs/secret-rotation.md`. Ask only once the Worker exists (secrets/AGENTS.md).
3. **Prove the adapter.** Replace `live/fixtures/balldontlie-games.json`, written by hand from the docs, with a recorded reply from a game day, and check the `status` text for halftime and delays against it.
