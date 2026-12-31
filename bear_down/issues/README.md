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
2026-12-06; ESPN's terms turned out to forbid our use, so BALLDONTLIE's
free plan carries them (Jim, 2026-12-12). Phase 2, the live scores
service, shipped on 2026-12-13, and its adapter was proven on the real games of
2026-12-25. What is left is
[the game clock](live-clock-from-the-status-text.md).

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

## Any week

Goal (Jim, 2026-12-28): one picked week that every page uses, past,
current or still to come (BEAR-025). Every page follows it. What is left is
[fresh weeks to come between deploys](weeks-to-come-between-deploys.md).

## Redesign

Goal (Jim, 2026-12-20): a much cleaner, more refined site that is easy
to find things in, with nothing removed
([decision 0021](../docs/decisions/0021-one-menu-and-a-place-for-everything.md)).
Step 1 (one menu on every page, and a place of its own for Schedule,
Watch and How it works) shipped with the decision; steps 2 to 5 are the `redesign-*`
issues, in order (step 5, a page of its own for Schedule, Watch and How
it works, is done). The three places' words are written once, in `bear_down_core::words`, for the app and the prerendered pages alike.

## Flags and personas

Goal: Bear Down's admin and testers sign in on `bear-down.jimhillr.com`
itself, with per-person flags and personas
([auth_sdk decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md),
[standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md)):
no `manage.bear-down.jimhillr.com`. Its Worker decides what they may do,
and fans still need no sign-in, see no sign-in prompt and make no extra
calls. The Worker's half is done (2026-12-24, `live/src/staff.rs`,
`authz/`), and so are its Auth0 application and API (infra's `auth0` stack)
and [the admin's page](../admin/README.md) (2026-12-28).
What is left, in order: [Delete my account](delete-my-account.md), which has
to be live before anyone but Jim is asked to sign in, then
[personas](flags-personas-7d-personas.md).

## Rooting by scenarios

Goal (Jim, 2026-12-26): each magic number is a scenario, a game matters when a
result moves a scenario's numbers, the Super Bowl pick is the sum of the
scenarios, and Picks is one list with a small note where a scenario
disagrees
([decision 0025](../docs/decisions/0025-a-scenario-for-every-magic-number.md)).
`scenarios-1` is done: `clinch.moves` in the guide holds each game's side and
what every result does. `scenarios-2` and `scenarios-3` gave way to
[provable picks](#provable-picks); `scenarios-4` is done: Picks is one list,
with no buttons to rank it by and no NFC North mode.
`scenarios-6` is done: each row has every way to
clinch ([clinch/README.md](../clinch/README.md#every-way-to-clinch)).
[rules-first-live-games](rules-first-live-games.md), which reads
`clinch.moves`, waits for nothing.

## Provable picks

Goal (Jim, 2026-12-27): "formalize our leans somehow. So that we can prove
them assuming some reasonable axioms". One goal, the Super Bowl, and a side
only when it holds however the other games are likely to go
([decision 0027](../docs/decisions/0027-a-pick-is-proven-from-stated-axioms.md)).
`provable-1` is done: the win chances are
[a yearly file](../data/yearly-curve/curve.toml) that `bear_down_clinch::curve`
reads. `provable-2` is done: `bear_down_clinch::side` proves a side exactly, in any
week, whenever that takes little enough work, and the guide file has the
answers (`proven`). It is one method for every week, with no
simulation: the current week first, then back toward week 1
([the plan](../docs/plans/2026-12-picks-from-week-one.md)). `provable-8` is done:
positions that can't be told apart are added up once (`clinch/src/side/merge.rs`).
`provable-6` is done: a limit on how often a game turns a tie on strength of
victory around (theorem 5 of the proof). It settles few games, and
[the plan](../docs/plans/2026-12-picks-from-week-one.md#what-the-limit-on-strength-of-victory-gives)
says why. Work `provable-12` for the tree and `provable-11`, then
`provable-7`, for the tables. They prove more games earlier in the season.
`provable-3` can go beside them. `provable-4` is done: Picks and Schedule show
the proven sides of the week being played, and a game that isn't proven yet
keeps its estimated pick under its own heading. `provable-10` is done: past
weeks show the sides proven before them, and a finished game is good or bad
for the proven side.
The curve is refitted once a year
([yearly-curve-refit-on-the-job-runner](yearly-curve-refit-on-the-job-runner.md)).
The fans' page is on the site ([How we pick a
side](../docs/user/how-we-pick.md)); `provable-5` finishes it.

## Only what can be checked

Goal (Jim, 2026-12-27): "I just want the verifiable results in the app", in
every week and for every team
([decision 0028](../docs/decisions/0028-only-what-can-be-checked.md)). The
record has the order. `rules-first-live-games` can start
now; `verifiable-2` to `verifiable-4` wait until the picks are proven in every
week (`provable-7`).

## Exact clinching

Goal (Jim, 2026-12-26): a provable method for which games affect a magic
number, tiebreakers included, "with verifiable proofs around it to
guarantee it's output is accurate"
([decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md)).
`exact-1` is done: the search is in the `bear_down/clinch` crate and every
fact it states is checked against a certificate
([clinch/README.md](../clinch/README.md)). `exact-3` is done: strength of
victory and of schedule are worked out exactly while games are left.
`exact-2` is done too: every finish of every last week since 2002 is held
against what is published ([clinch_truth/README.md](../clinch_truth/README.md)). Work
`exact-4` next. `exact-10` runs the long checks every week. `exact-11`
(numbers no higher than needed) is separate.
`exact-5` to `exact-8` are separate and wait only for `exact-4`; `exact-8`
fuzzes the finished proofs.
The sides (`scenarios-1`) are worked out in that crate too, and nothing else
in the scenarios work waits: later `exact` to-dos make the same
answers more exact without changing their shape.
What each game this week can do to a goal is proven (the main part of
`exact-4`). Its to-do keeps what is left, tight magic numbers, and `exact-12`
settles more games in time. Nothing waits for either.
[ties-in-the-clinching-answers](ties-in-the-clinching-answers.md) counts fewer
of the ties still to come, for later.
`exact-9` is done: a tie that can't change the goal no longer holds it back.

## Biggest threats

Goal (Jim, 2026-12-29): one list of a team's biggest threats on the site,
with a way for fans to say where they disagree. A threat to the 1 seed, to
the division and to a wild card are one number in one unit
([the plan](../docs/plans/2026-12-biggest-threats.md)). It reads what the
method already adds up and changes no pick. The rows are built
(`bear_down threats`) and the list is on the site as the Threats place
(BEAR-030), from week 13 on. `threats-3` brings the rows for all 32 teams
inside 10 minutes a week in the first half of a season, where they take
hours today, and then opens the list earlier.
[threats-weekly-run-from-week-1](threats-weekly-run-from-week-1.md) opens it
from week 1 with one run a week (Jim, 2026-12-30), which comes first.
[threats-between-deploys](threats-between-deploys.md) keeps the list up to
date when a game ends, and [threats-for-the-picked-week](threats-for-the-picked-week.md)
lets it follow the week bar.
