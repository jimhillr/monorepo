---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Real time / Phase 2: Live scores"
order: 20
added: 2026-12-06
---

Finish Bear Down's live loop from the [plan](../docs/plans/2026-12-real-time.md) ([decision 0015](../docs/decisions/0015-live-data-apart-from-the-simulation.md)). Jim chose ESPN's public scoreboard shown on the page with a free keyed API double-checking finals (2026-12-06, in the decision).

Done (2026-12-12): the vendor-neutral Worker in [bear_down/live](../live/README.md): the `Scoreboard` Durable Object polling on alarms only in game windows, the `Source` trait with a fixture seat, the [`bear-down-live/1` format](../docs/live-format.md), `GET /live/scoreboard.json` with `fetched_at`, `source` and `next_poll_seconds`, the cross-check of finals, the 30,000-a-day cap answering `paused`, no cookies or per-fan logs, and the health endpoints and `/version.json`. It is not deployed (its `deploy` task says why).

Left, in order:

1. **Vendor terms and sign-off.** Read ESPN's (Disney's), API-Sports' and BALLDONTLIE's own terms and limits, and ask Jim to sign off the keyed vendor. On 2026-12-12 the cloud sandbox couldn't reach any of their sites, and Jim chose to wait until the terms are read first-hand (the hosts must be allowed in the environment's network settings). Third-party summaries say Disney's terms ban "a robot, spider, script, or other automated means", which a poller of `site.api.espn.com` is: bring that to Jim with the primary text. Build nothing against a vendor before his sign-off.
2. **Adapters.** One per signed-off seat in `live/src/source.rs`, each with a recorded reply in `live/fixtures/` and tests; prove the ESPN adapter against the live endpoint in CI on a GitHub runner, which can reach it. The keyed API's key is a Worker secret, with its entry in `standards/settings.toml`.
3. **Ship it.** Remove the `deploy` override in `live/mise.toml`, set `DEPLOY_URL` and `SOURCE`, and add a `load` eval (oha against `wrangler dev --var SOURCE:fixture`, PERF rules), a threat model entry in `docs/threat.toml`, `docs/cost.toml` usage, `docs/isolation.md`, the vendor's row in the plan and the Durable Object alarms in the schedule inventory (`standards/docs/scheduled-tasks/`).

The subdomain move ([issue](jimhillr-com-phase-4-move-to-subdomain.md)) should land first or with step 3, so a rate limiting rule can protect the account's request allowance.
