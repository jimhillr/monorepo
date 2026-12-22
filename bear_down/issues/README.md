# Notes on bear_down's issues

Build v1 in this order: priority issues first, then the backlog. Each issue
links the decision that explains it.

## Prediction model

Goal: odds and picks a fan can trust, checked against past seasons and
shown on the page. Plan and findings:
[docs/plans/2026-12-prediction-model.md](../docs/plans/2026-12-prediction-model.md).
Judge each one with `bear_down backtest` and the
[model scorecard](../docs/model-scorecard.md) it writes.

## Cheapest way to watch

Goal: BEAR-013, the least a fan pays to watch every remaining game at
home, per team, home market and antenna. The design is in
[the plan](../docs/plans/2026-12-cheapest-way-to-watch.md). Phase 1 needs
the kickoff times from #1146 on `main`; each phase needs the one before.

## Real time

Goal (Jim, 2026-12-06): a fan needs no other site than ours during a
game. Live scores, estimates and the full simulation each run at their
own speed ([decision 0015](../docs/decisions/0015-live-data-apart-from-the-simulation.md));
the design, costs and trust rules are in
[the plan](../docs/plans/2026-12-real-time.md). Phase 1 (hourly game-day
rebuilds) shipped with the plan. Jim chose the live score source on
2026-12-06 (ESPN shown, a keyed API checking finals); phase 2 starts by
verifying both vendors' terms.

## Odds on events

Goal (Jim, 2026-12-14): compute the odds only when something that moves
them changes (a final, the model, the algorithm), keep them in D1 and
serve them from the API, so others can pay for them by HTTP 402
([decision 0019](../docs/decisions/0019-odds-computed-on-events-served-by-the-api.md)).
Each phase needs the one before, except phases 5 and 6, which need only
phases 1 and 2. Phase 7 starts the computation on a final from Bear
Down's own live Worker (it folds in the old game-day trigger, Jim
2026-12-14), needs phases 1 and 2, and waits for Jim's call on Workers
Paid. Selling the odds is the "Paid live API" epic.

## Redesign

Goal (Jim, 2026-12-20): a much cleaner, more refined site that is easy
to find things in, with nothing removed
([decision 0021](../docs/decisions/0021-one-menu-and-a-place-for-everything.md)).
Step 1 (one menu on every page, and a place of its own for Schedule,
Watch and How it works) shipped with the decision; steps 2 to 5 are the `redesign-*`
issues, in order (step 5, a page of its own for Schedule, Watch and How
it works, is done). After them comes tidying the code behind those pages ([places-share-words-with-the-app](places-share-words-with-the-app.md); How it works' words are shared already).
