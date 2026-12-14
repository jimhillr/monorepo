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
them changes (a final, the model, the algorithm), not on a schedule.
[Decision 0019](../docs/decisions/0019-odds-computed-on-events-served-static.md)
keeps serving them as static files and keeps D1 for the record. Phase 1
(the inputs key) comes first; phases 2 and 3 need it. Phase 4 waits for
one of its triggers and for Jim's call on Workers Paid.
