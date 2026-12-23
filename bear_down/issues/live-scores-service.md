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

Deployed (2026-12-13), with its `bear-down-live.jimhillr.com` host in infra's `zones.rs`, the page showing the scores (BEAR-015) and Jim's key, added the same day ([runbook](../../standards/docs/runbooks/add-balldontlie-key.md)). Shipped fast for NFL Sunday; the follow-ups are their own issue files, so this one closes when they do:

1. [live-recorded-reply-fixture](live-recorded-reply-fixture.md): prove the adapter against real game-day replies, which the Worker keeps for one game day since 2026-12-22 (`live/src/sample.rs`).
2. Load evals: done 2026-12-23 for every route (`live-*-under-load` in [evals.toml](../evals.toml), `mise run perf` in `bear_down/live`); loading the pass routes with a real pass is [live-load-eval-with-a-pass](live-load-eval-with-a-pass.md).
3. Isolation and schedules: done 2026-12-13 ([docs/isolation.md](../docs/isolation.md); the Durable Object's alarms are in `live/alarms.toml`, listed by `chores schedules`).
4. Zone rate limiting rule for the live host: done 2026-12-13 (infra's `rate_limit.rs`, step 4 in the risk model).
5. Off `workers.dev`: done 2026-12-14 (`workers_dev = false`).
6. On Bear Down's API host: done 2026-12-22 (cost decision 0005 point 9). The Worker deploys under a resource ID on `api.bear-down.jimhillr.com`; the page, `DEPLOY_URL`, the evals and the rate limiting rule use that host, and the old Worker and host are retired in `standards/resources.toml`. Jim moved the key the same day (HUM-30QV): he deleted it from the old Worker, revoked the old key and made a new one for the new Worker.

The site pass is separate work (the `live-scores-*` pass issues).
