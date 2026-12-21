---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Odds on events / Phase 7: Start on a final"
order: 70
added: 2026-12-14
---

Start the odds computation when a game goes final, from Bear Down itself, instead of on GitHub's clock ([decision 0019](../docs/decisions/0019-odds-computed-on-events-served-by-the-api.md) point 7, seat b). This folds in the old game-day trigger issue (Jim, 2026-12-14: "Ya fold it in").

**The plan is written:** [2026-12-odds-compute-on-final](../docs/plans/2026-12-odds-compute-on-final.md) (trigger, the Container, how it writes D1 with no credential, the retry while nflverse catches up, cost at 5x and 100x) and its [vendor register row 23](../../reliability/docs/vendors.md#23-compute-for-bear-downs-odds). Work it phase by phase, one PR each:

1. **Done (2026-12-21):** `bear_down compute serve` in the CLI (`cli/src/compute/`) and the Container image (`cli/Dockerfile`), tested against a fixture `games.csv` ([Running the CLI](../docs/rooting-json.md#the-odds-container)). No deploy.
2. **Done (2026-12-21):** the `Oddsmaker` Durable Object in the live Worker (`live/src/oddsmaker.rs`, `live/src/glue/oddsmaker.rs`): hand-off from `Scoreboard` on a final, pending set and retry schedule, the container call, the answer checks and the D1 batch through the `DB` binding, behind `ODDS_SEAT = "off"`. Tested natively, including a real `compute serve` answer run through the checks and the batch on SQLite.
3. Turn it on (its HTTPS is post-quantum since the CLI moved to rustls on `aws-lc-rs`, `cli/src/tls.rs`): the `[[containers]]` entry for `Oddsmaker` in `live/wrangler.toml` (`standard-4`, at most one instance) and a local run under `wrangler dev` with the container, which phase 2 couldn't do without it; image build in Push Main CI/CD, the deploy token's Containers permission (declared in `infra`, approved by Jim in pane), the free-tier check's allowance, cost.toml and free-tiers.md, then `ODDS_SEAT = "container"`; measure the first Sunday and update the user guide's timing (its "How fast the odds update after a final" section lists the windows).

**Jim approved (2026-12-19)** Workers Paid for this Container ("Yes, use the Container", then "Lets just go container" over a plain Worker).

**If Jim declines,** the fallback: a dev-plane Cloudflare Worker cron (free plan, $0 now, at 5x and at 100x; the free plan allows 5 cron triggers per account, the tightest limit) that, every 10 minutes in the game windows, calls GitHub's `workflow_dispatch` for bear-down-gameday.yml with `actions: write` on this one repository, a token minted per call from secret management (never stored), declared and approved in pane. Ruled out there: the live scores Worker dispatching GitHub on a final (product plane calling a dev-plane service), GitLab pipeline schedules (about 570 CI minutes a month against a 400-minute budget).

When either lands, keep the workflow's own schedule as the fallback, and update the user guide's timing (its "How fast the odds update after a final" section lists the windows).
