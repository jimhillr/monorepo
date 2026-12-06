---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Real time / Phase 2: Live scores"
order: 20
added: 2026-12-06
---

Build Bear Down's live loop from the [plan](../docs/plans/2026-12-real-time.md) ([decision 0015](../docs/decisions/0015-live-data-apart-from-the-simulation.md)). **Blocked until Jim has signed off the live score source** ("Open for Jim" in the decision); first read each candidate's own terms and limits (ESPN's public scoreboard, API-Sports, BALLDONTLIE) and bring the pick to him. Then: a Rust Worker of Bear Down's own (`bear_down/live`, workers-rs) with one SQLite-backed Durable Object that polls the source about every 10 seconds on alarms, only in game windows, and never on a Cron Trigger; a source adapter per seat behind one trait; the `bear-down-live/1` format documented in `docs/`; `GET /live/scoreboard.json` with the fetch time, source and a `next_poll_seconds`; the cross-check of finals against the second source; a hard cap of 30,000 requests a day that answers "paused"; no cookies and no per-fan logs. Develop against recorded fixtures, since the cloud sandbox can't reach `site.api.espn.com`, and prove the adapter in CI. Ship with `/version.json` and the health endpoints, a `load` eval (PERF rules), a threat model entry, `docs/cost.toml` usage, `docs/isolation.md`, the vendor's row in the plan and the alarms in the schedule inventory. The subdomain move ([issue](jimhillr-com-phase-4-move-to-subdomain.md)) should land first or with it, so a rate limiting rule can protect the account's request allowance.
