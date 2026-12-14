---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Odds on events / Phase 7: Start on a final"
order: 70
added: 2026-12-14
---

Start the odds computation when a game goes final, from Bear Down itself, instead of on GitHub's clock ([decision 0019](../docs/decisions/0019-odds-computed-on-events-served-by-the-api.md) point 7, seat b). This folds in the old game-day trigger issue (Jim, 2026-12-14: "Ya fold it in"), because the live scores Worker already sees each final and can start the recompute itself.

**The problem it solves.** On 2026-12-13, an NFL Sunday, GitHub created 1 of the 10 runs [bear-down-gameday.yml](../../.github/workflows/bear-down-gameday.yml) asked for, 8 hours late, and this repo's other schedules start 12 to 16 hours late (measured in [fast-guide-refresh](fast-guide-refresh.md) step 3). GitHub documents that scheduled runs can be delayed or dropped under load, so a final can miss the guide until Nightly CD, which itself starts hours late. The computation is about 3 minutes once started; the start is the gap.

**The seat.** A Cloudflare Container running `bear_down`, started by the live Worker's `Scoreboard` Durable Object when a game goes final, which runs `bear_down stale` against the current key in D1 and, when the key changed, computes the guides and writes them to D1 (decision 0019 points 1 and 3). The product's own Durable Object starts the product's own compute, so no product-plane service calls a dev-plane one ([planes](../../standards/docs/planes.md)). The final the feed sees is BALLDONTLIE's; it only starts the run, and the odds are still computed from nflverse's `games.csv` (point 5), so a run that finds nflverse not yet updated retries a few times over the next half hour.

**Needs Jim.** Workers Paid ($5 a month, Jim's budget call under cost decision 0002; the compute is about 220 of the 375 included vCPU-minutes a month whatever the fans), and a D1 write credential the Container gets per run from the broker, declared and approved in pane ([iam decision 0001](../../iam/docs/decisions/0001-iam-domain.md)). First write the plan: how the Container writes D1 without a standing token, its row in the [vendor register](../../reliability/docs/vendors.md), the retry while nflverse catches up, and the cost at 5x and 100x. Ask Jim for the Paid sign-off with that plan.

**If Jim declines Paid,** the fallback from the old issue: a dev-plane Cloudflare Worker cron (free plan, $0 now, at 5x and at 100x; the free plan allows 5 cron triggers per account, the tightest limit) that, every 10 minutes in the game windows, calls GitHub's `workflow_dispatch` for bear-down-gameday.yml with `actions: write` on this one repository, a token minted per call from the broker (never stored), declared and approved in pane. Ruled out there: the live scores Worker dispatching GitHub on a final (product plane calling a dev-plane service), GitLab pipeline schedules (about 570 CI minutes a month against a 400-minute budget).

When either lands, keep the workflow's own schedule as the fallback, and update the user guide's timing.
