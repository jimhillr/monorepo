# 0019. Odds are computed when their inputs change, and served as static files

- Status: Proposed; accepted by Jim's approval of the pull request that adds it
- Date: 2026-12-14
- Refines: point 5 of [0015](0015-live-data-apart-from-the-simulation.md)
  (the simulation stays at build time) and the nightly rebuild of
  [0009](0009-cloudflare-pages-nightly-cd.md)
- Keeps: [0016](0016-track-record-in-bear-downs-own-database.md) (the
  record in Bear Down's own D1 database)
- Related: [gameday-reliable-trigger](../../issues/gameday-reliable-trigger.md),
  [fast-guide-refresh](../../issues/fast-guide-refresh.md),
  [cost decision 0004](../../../cost/docs/decisions/0004-per-user-cost-estimates.md)
  (scales are users), [cost decision 0005](../../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)
  (API access categories),
  [forge decision 0009](../../../forge/docs/decisions/0009-private-github.md)
  (CI off forge runners)

## Context

Jim, 2026-12-14: "Now that we have an API and database in bear down...
Should we really be statically building the probabilities or is that
something that can be calculated only when the model changes (or when a
game ends or we change the algorithm) and stored in the database?"

Two questions are folded together there: **when** the odds are computed,
and **where** they are kept and served from.

What happens today:

- **When.** Odds change only when an input changes: a game goes final in
  nflverse's `games.csv`, the model changes (`bear_down_core::MODEL_VERSION`,
  the day of the last change that moves a published number), or the
  simulator's code changes. On game days the
  [game-day workflow](../../../.github/workflows/bear-down-gameday.yml)
  already runs `bear_down stale` and rebuilds only when a listed game has
  gone final, and a change to the code reaches the site through Push Main
  CI/CD. But Nightly CD rebuilds every night whatever changed (about 6
  minutes of data on 4 cores, 14 for the whole archive when it is not
  reused), and GitHub starts scheduled runs hours late or not at all
  (measured 2026-12-13 in [fast-guide-refresh](../../issues/fast-guide-refresh.md)
  step 3), so "on a final" is really "on a final, when GitHub gets to it".
- **Where.** The odds are static files in the site's Workers static
  assets: `rooting.json`, `teams/<team>.json` and `archive/`, with the
  Bears' guide prerendered into `index.html` (WEB-201, and Jim's rule to
  prerender what users see at build time). Bear Down's D1 database,
  `jimhillr-bear-down`, holds only the published record, which the live
  Worker's `Recorder` copies from the public site after each build
  (decision 0016). The API host serves only live scores, `site-only`.
- **How heavy.** The 32 guides take about 20 seconds on 4 cores (80 CPU
  seconds); a week that just completed adds about 4 minutes; the whole
  archive is about 14 minutes on 4 cores (about 56 CPU minutes), needed
  only when the model or simulator changes. Workers Free allows 10 ms of
  CPU per invocation; Workers Paid allows up to 5 minutes, 15 for an
  hourly Cron Trigger. Containers need Workers Paid.

The work to compute is set by **events** (about 272 regular-season games,
a handful of model changes a season), not by **fans**. The work to serve
is set by fans. That split is the heart of the answer.

## Decision

1. **Compute only when an input changes.** Every build names its inputs
   in one key, `inputs`: a hash of the finals it used (every game with a
   score in `games.csv`), `MODEL_VERSION` and the simulator's source (the
   `bear_down/core` tree). `rooting.json` and every team guide carry it.
   `bear_down stale` grows into the one test of "is there anything new to
   compute": the live guide's key against the key the inputs make now.
   Same key, no simulation, whatever started the run (game-day check,
   Nightly CD, a deploy of a change that doesn't touch the odds). Nightly
   CD still redeploys, so expired secrets and broken deploys still show
   within a day, but it reuses the last release's data when the key
   matches.
2. **The three events that recompute** are the ones Jim named: a final
   (a new score in `games.csv`, or a corrected one), a model change (a new
   `MODEL_VERSION`) and an algorithm change (the simulator's source).
   Past weeks in `archive/` are recomputed only by the last two, or for
   the week a final just completed.
3. **The odds keep being served as static files**, not from D1 through the
   API. Static asset requests are free and unlimited on every plan; a Worker
   route reading D1 costs a Worker request per fan read (cached reads too),
   which is what decides cost at 100x, and the page would still need a
   build to prerender the guide, so there would be two paths to keep in
   step. The static site also keeps working with no Worker or database at
   all, which is Bear Down's self-hosted seat (decision 0015 point 8).
4. **D1 stays the record of what was published, now with its inputs.**
   The `Recorder` keeps each build's `inputs` key with its row, so the
   record says which final, model or algorithm change moved each number,
   and a build whose key it has already kept adds no row. No new table
   and no new address: the record is still read only by the deploy.
5. **The compute is a port with three seats**, like every vendor
   dependency: (a) a forge runner, today's GitHub Actions job on a free
   4-core runner of this public repository, started by a clock that keeps
   time ([gameday-reliable-trigger](../../issues/gameday-reliable-trigger.md));
   (b) Bear Down's own Cloudflare Container, started by the live Worker's
   `Scoreboard` Durable Object when a game goes final, then writing the
   new files with a deploy of the same `main` commit; (c) a self-hosted
   runner on Flux. Seat (a) is on now. Seat (b) is designed and off until
   one trigger fires: forge decision 0009 takes CI off forge runners, the
   repository goes private, or the clock trigger can't get its permission.
   It needs Workers Paid ($5 a month), which is Jim's budget call (cost
   decision 0002). It also fixes the plane problem the clock trigger works
   around: the product's own Durable Object starts the product's own
   compute, so nothing in the product plane calls the dev plane.
6. **A paid predictions API, when it comes, serves what was published.**
   [paid-live-predictions-api](../../issues/paid-live-predictions-api.md)
   copies each published build into D1 (or R2) at publish time and serves
   it as a `monetized` endpoint under cost decision 0005. It never
   simulates inside a request: the CPU limits above rule that out on
   Workers Free and make it slow on Paid.

## Options

Traffic for the costs below, as cost decision 0004 asks: a fan opens the
guide about 8 times a month and each open reads about 3 data files, so 24
reads per monthly active user (MAU); a Sunday carries about 15% of a
month's reads. Compute is per event and does not grow with fans.

| Option | When it computes | Where the odds live | Money a month (Now / 5x / 100x) | What binds first | Effort |
| --- | --- | --- | --- | --- | --- |
| A. Today | On a final (game days), every night, on every deploy | Static files | $0 / $0 / $0 | GitHub starting scheduled runs late; about 6 to 14 minutes of runner a night for nothing | None |
| **B. Inputs key, static serving, D1 keeps the record with its key (chosen)** | Only when finals, model or simulator change | Static files; the record and keys in D1 | $0 / $0 / $0 | The trigger's clock until gameday-reliable-trigger lands | About 3 PRs |
| C. CI computes on events, writes odds to D1, the page reads them from the API (`site-only`) | Same as B | D1, served by the live Worker | $0 / $0 / $5 (Workers Paid) | Workers requests: about 360,000 on a Sunday at 100x, past the free 100,000 a day; at 5x, about 18,000 a Sunday beside live scores' 30,000 cap | About 5 PRs, and the prerender still needs a build |
| D. Bear Down's own Container computes on a final, writes D1, the API serves | On the live feed's final, within a minute or two | D1, served by the live Worker | $5 / $5 / $5 (Workers Paid; about 220 of the 375 included vCPU-minutes a month) | Jim's budget call; then as C for serving | About 8 PRs |
| E. Simulate inside a Worker request or a Workflow step | On demand | Computed per request | Not possible on Free (10 ms CPU); on Paid, seconds per fan and 80 CPU seconds per refresh | CPU per invocation | Ruled out |

B keeps C's and D's good part, computing only when something changed, and
leaves serving where it is free. D's compute seat is kept as seat (b) in
point 5, without moving serving to the API.

## Cost at scale

MAU per Bear Down at the cost 0004 baselines. Compute is the same at
every scale: about 30 guide refreshes in a game-heavy month (about 3
minutes each on a free 4-core runner, most of it setup) and a few week
archives; an archive rebuild only on a model or simulator change.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1,000 MAU) | $0 | None from the odds: static reads are free and unlimited; D1 rows written fall (a row only per new key) | About 3 sessions (the issue files below) |
| 5x (5,000 MAU) | $0 | None from the odds; live scores' own 30,000-a-day cap is what Bear Down uses of the account's Workers requests | None more |
| 100x (100,000 MAU) | $0 | None from the odds. If seat (b) is turned on: $5 a month Workers Paid, Jim's call, with compute inside its included vCPU-minutes whatever the fans | None more; seat (b) is about 3 sessions when a trigger fires |

## Downsides

- Static files change only with a deploy, so a final reaches the guide in
  minutes (a run plus a deploy), not seconds. The live page already shows
  the score at once and labels its estimates (decision 0015 point 4); the
  guide's odds follow when the run lands.
- The inputs key must cover everything that moves a number. Missing an
  input (say, team ratings from another file) would leave a stale guide
  looking current. The key's test lists each input, and a change that adds
  an input adds it to the key in the same PR.
- Seat (a) still depends on a forge runner and on a clock outside the
  product until gameday-reliable-trigger lands or seat (b) turns on.
- Nobody outside can query the odds yet; that waits on the paid API and
  its gates, as before.
