# 0019. Odds are computed when their inputs change, kept in D1 and served by the API

- Status: Proposed; Jim chose "compute on events and serve via the API"
  (2026-12-14), and it is accepted by his approval of the pull request
  that adds it
- Date: 2026-12-14
- Changes: point 5 of [0015](0015-live-data-apart-from-the-simulation.md)
  (the simulation's output stays static files) and the nightly rebuild of
  [0009](0009-cloudflare-pages-nightly-cd.md)
- Amended: 2026-12-24, [only the newest computations are kept](#amendment-2026-12-24-only-the-newest-computations-are-kept)
  (point 3)
- Keeps: [0016](0016-track-record-in-bear-downs-own-database.md) (the
  record in Bear Down's own D1 database)
- Related: [odds-compute-container-seat](../../issues/odds-compute-container-seat.md),
  [fast-guide-refresh](../retros/2026-12-22-fast-guide-refresh.md),
  [paid-live-predictions-api](../../issues/paid-live-predictions-api.md),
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
  (measured 2026-12-13 in [fast-guide-refresh](../retros/2026-12-22-fast-guide-refresh.md)
  step 3). A new final reaches fans only through a whole deploy.
- **Where.** The odds are static files in the site's Workers static
  assets: `rooting.json` (about 43 KB a team), `teams/<team>.json` and
  `archive/`, with the Bears' guide prerendered into `index.html`
  (WEB-201, and Jim's rule to prerender what users see at build time).
  Bear Down's D1 database, `jimhillr-bear-down`, holds only the published
  record (decision 0016). The API host serves only live scores,
  `site-only`.
- **How heavy.** The 32 guides take about 20 seconds on 4 cores (80 CPU
  seconds); a week that just completed adds about 4 minutes; the whole
  archive is about 14 minutes on 4 cores (about 56 CPU minutes), needed
  only when the model or simulator changes. Workers Free allows 10 ms of
  CPU per invocation; Workers Paid allows up to 5 minutes, 15 for an
  hourly Cron Trigger. Containers need Workers Paid.

The work to compute is set by **events** (about 272 regular-season games,
a handful of model changes a season), not by fans.

I first recommended keeping the odds as static files, because static
asset requests are free and unlimited while an API read is a Worker
request. Jim chose the API (2026-12-14): "The advantage of serving via
our API is someone might [pay] via the 402 endpoint..so I think we should
compute on events and serve via the api." Our odds are our own work,
built from nflverse data (CC-BY-4.0), so they can be sold under cost
decision 0005 where BALLDONTLIE's scores never can. A database the API
reads also lets new odds reach fans without a deploy.

## Decision

1. **Compute only when an input changes.** Every computation names its
   inputs in one key, `inputs`: a hash of the finals it used (every game
   with a score in `games.csv`), `MODEL_VERSION` and the simulator's
   source (the `bear_down/core` tree). `bear_down stale` grows into the
   one test of "is there anything new to compute": the latest key in D1
   against the key the inputs make now. Same key, no simulation, whatever
   started the run.
2. **The three events that recompute** are the ones Jim named: a final
   (a new score in `games.csv`, or a corrected one), a model change (a new
   `MODEL_VERSION`) and an algorithm change (the simulator's source).
   Past weeks in `archive/` are recomputed only by the last two, or for
   the week a final just completed.
3. **D1 is where the odds live.** A new table in `jimhillr-bear-down`,
   `bear_down_odds`, keeps one row per team per computation (`inputs`,
   `team`, `season`, `week`, `model`, `computed_at`, `guide` as JSON, the
   same shape as `teams/<team>.json`). Rows are appended, never changed,
   like the record (triggers refuse updates and deletes), so every number
   we ever served stays answerable (since the 2026-12-24 amendment, only
   the newest 30 computations are kept). The computing job writes its 32 rows
   in one batch and only then marks the key current, so a reader never
   sees half a computation.
4. **The API serves them.** The API Worker
   (`api.bear-down.jimhillr.com`) answers `GET /v1/odds/<team>.json` with
   that team's current guide, and `GET /v1/odds/<team>/<inputs>.json` for
   a past computation, with an `ETag` of the key. Each is declared in
   [api.toml](../api.toml) with `sources = ["nflverse"]`:
   - `site-only` first, read by our page with its site pass, while x402
     isn't working end to end;
   - then **`monetized`** (cost 0005 point 2): our site free and
     shadow-billed, anyone else paying per call by HTTP 402, with a price,
     its own `pay_to` and a voluntary nflverse share, once the gates in
     [paid-live-predictions-api](../../issues/paid-live-predictions-api.md)
     hold.
5. **BALLDONTLIE never reaches a sold number.** Its terms forbid any
   substitute feed, paid or free (cost 0005 point 4). Odds are computed
   only from nflverse finals. If fast-guide-refresh step 4 ever moves the
   guide on a provisional final from our live feed, those odds are kept
   apart (a `provisional` flag on the row) and served only `site-only`,
   never on a `monetized` endpoint; the monetized answer stays on the last
   nflverse-only computation until nflverse has the final. Built
   2026-12-22 for finals both live sources agree on: the rows are named by
   their own pointer, `bear_down_odds_provisional`, and served only by the
   site-only `/v1/site/odds/<team>.json`, which the page reads; it fires
   once a second live source exists ([live/README.md](../../live/README.md)).
6. **The page reads the API, and the build keeps a copy.** The page
   fetches the current guide from `/v1/odds/<team>.json` with its site
   pass (since 2026-12-22 from `/v1/site/odds/<team>.json`, the same guide
   unless a provisional one is newer, point 5), so a final reaches fans within minutes with no deploy. The build
   still prerenders the guide into `index.html` and keeps
   `teams/<team>.json` as a static copy (WEB-201, Jim's prerender rule),
   read from D1 like the record. The page shows that copy at first paint
   and falls back to it when the API doesn't answer, so the site works
   with no Worker or database at all, Bear Down's self-hosted seat
   (decision 0015 point 8). Nightly CD keeps redeploying so the copy and
   the deploy path stay fresh, but simulates only when the key changed.
7. **The compute is a port with three seats**, like every vendor
   dependency: (a) a forge runner, today's GitHub Actions job on a free
   4-core runner of this public repository, started by a clock that keeps
   time,
   writing D1 with the deploy job's Cloudflare token (which already holds
   D1 Write); (b) Bear Down's own Cloudflare Container, started by the
   live Worker's `Scoreboard` Durable Object when a game goes final;
   (c) a self-hosted runner on Flux. Seat (a) is on now. Seat (b) is
   designed and off until one trigger fires: forge decision 0009 takes CI
   off forge runners, the repository goes private, or the clock trigger
   can't get its permission. It needs Workers Paid ($5 a month), which is
   Jim's budget call (cost decision 0002), and it removes the plane
   problem the clock trigger works around: the product's own Durable
   Object starts the product's own compute. Amended 2026-12-14 (Jim: "Ya
   fold it in"): the clock trigger is folded into seat (b), so starting the
   compute on a final is planned work
   ([odds-compute-container-seat](../../issues/odds-compute-container-seat.md)),
   waiting only on Jim's Workers Paid call, with the clock trigger kept as
   its fallback if he declines.
8. **Nothing simulates inside a request.** The CPU limits above rule it
   out on Workers Free and make it slow and costly on Paid; the API only
   reads rows.
9. **The archive and the record stay as they are for now.** Past weeks
   stay static files (they change only on a model change), and the record
   stays deploy-read only (decision 0016 point 3). Either can follow the
   odds into the API later as its own decision.

## Options

Traffic for the costs below, as cost decision 0004 asks: a fan opens the
guide about 8 times a month; each open reads about 3 data files and, for
API options, mints one site pass, so 24 static reads or about 32 Worker
requests per monthly active user (MAU); a Sunday carries about 15% of a
month. Compute is per event and does not grow with fans.

| Option | When it computes | Where the odds live | Money a month (Now / 5x / 100x) | What binds first | Effort |
| --- | --- | --- | --- | --- | --- |
| A. Today | On a final (game days), every night, on every deploy | Static files | $0 / $0 / $0 | GitHub starting scheduled runs late; a deploy per final | None |
| B. Inputs key, static serving, D1 keeps only the record (first recommended) | Only when an input changes | Static files | $0 / $0 / $0 | A deploy per final; nothing to sell | About 3 PRs |
| **C. Inputs key, odds in D1, the API serves them, the build keeps a copy (Jim's choice)** | Only when an input changes | D1, served by the API Worker; static copy at build | $0 / $0 / $5 (Workers Paid), less any 402 income | Workers requests: about 480,000 on a Sunday at 100x, past the free 100,000 a day; at 5x about 24,000 a Sunday beside live scores' 30,000 cap | About 6 PRs |
| D. As C, computed by Bear Down's own Container on each final | On the live feed's final, within a minute or two | As C | $5 / $5 / $5 (Workers Paid; about 220 of the 375 included vCPU-minutes a month) | Jim's budget call | About 9 PRs; kept as seat (b) |
| E. Simulate inside a Worker request or a Workflow step | On demand | Computed per request | Not possible on Free (10 ms CPU); on Paid, seconds per fan and 80 CPU seconds per refresh | CPU per invocation | Ruled out |

## Cost at scale

MAU per Bear Down at the cost 0004 baselines. Compute is the same at
every scale: about 30 computations in a game-heavy month (about 3
minutes each on a free 4-core runner, most of it setup), each writing 32
rows of about 43 KB.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1,000 MAU) | $0 | Workers requests: about 4,800 on a Sunday from the odds, beside live scores' own 30,000 cap, of the account's 100,000 a day; D1 storage about 40 MB a season of 5 GB | About 6 sessions (the issue files below) |
| 5x (5,000 MAU) | $0 | Workers requests: about 24,000 on a Sunday from the odds plus up to 30,000 from live scores, over half the account's 100,000 a day, shared with the gate and every other Worker | None more |
| 100x (100,000 MAU) | $5 a month Workers Paid (about 3.2 million odds requests a month, inside its 10 million included), less what third parties pay through 402 | Workers requests a day: about 480,000 on a Sunday, past the free 100,000, which is what forces Workers Paid; D1 rows read about 3.2 million a month, inside Paid's 25 billion | None more; seat (b) is about 3 sessions when a trigger fires |

## Downsides

- Fans' reads now cost Worker requests where static files cost nothing,
  so Bear Down reaches Workers Paid sooner (at about 100x instead of
  never from the odds). 402 income from third parties is what is meant to
  pay for it.
- A second path to keep in step: the page's API read and the build's
  static copy. The copy is the same rows read at build time, and a test
  checks that the page renders both the same.
- The inputs key must cover everything that moves a number. Missing an
  input would leave a stale guide looking current. The key's test lists
  each input, and a change that adds an input adds it to the key in the
  same PR.
- CI writes product data to D1 with the deploy token, as the deploy
  already does for migrations: a broken run could append bad odds. Rows
  are append-only and keyed, so the fix is a new computation, and the
  API serves only a key the job marked current after a full batch.
- Seat (a) still depends on a forge runner and on a clock outside the
  product until seat (b) turns on.

## Amendment 2026-12-24: only the newest computations are kept

Point 3 kept every computation for good, on an estimate of one a day. The
cost audit of 2026-12-24 (finding 1) found otherwise, and measuring again
agreed: on 2026-12-24 a computation was 32 rows and 996 KB (91 KB
gzipped). On 2026-12-28, with fewer games left and shorter pages, it was
435 KB (31 KB gzipped); earlier in a season it is larger. The record shows
65 different inputs keys in the week to 2026-12-28, about 9 a day, because
a moved betting line changes the key too. So the table grows by 4 to 10 MB
a day with nothing removing rows. Storage is cheap (5 GB included), but
the nightly backup keeps 87 copies of each database in a 1 GiB budget and
refuses one past 24 MiB gzipped. At the larger size this table alone
passes the first at about 136 computations, two weeks of them, and the
second at about 270.

Where the text above differs, these win:

- **The table keeps the newest 30 computations**, about three days, and
  always the current and the provisional one, however old: at most 32
  computations, up to about 30 MB. A row still never changes.
- **The database removes the older ones itself.** Triggers on
  `bear_down_odds_current` and `bear_down_odds_provisional`
  (`live/migrations/0008_bear_down_odds_bounded.sql`) do it in the
  transaction that names a new key, so both writers, the release step and
  the odds Container's `Oddsmaker`, are covered and neither needs new
  code. The database refuses to delete a computation being served.
- **"Every number we ever served stays answerable" now means the
  [record](0016-track-record-in-bear-downs-own-database.md)**, which keeps
  what each build of the site published (every team's playoff and Super
  Bowl odds and every game's chance) for good and which this doesn't
  touch. `GET /v1/odds/<team>/<inputs>.json` answers 404 for a key past
  the newest 30. What is lost is the rest of an old guide (its reasons and
  ranked games) and any computation served between two builds of the site.

**Reads checked:** the API's current and past routes, the page's route,
`/infoz`, the `Oddsmaker`'s current key and the release step's reuse of
current rows all read the current or provisional computation, or a key
someone holds from an answer cached for at most a day. `odds_tally` comes
from the `Oddsmaker`'s own storage and the record from its own table.

**Not chosen:** leaving the table out of the backup (it would still grow
without end, and a restored site would have no odds until the next
computation), and keeping rows by age (a busy week would break the bound).

| Scale | Money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0 | Backup storage: up to about 240 MB of the 1 GiB budget (2.7 MB, 87 copies) | This change |
| 5x fans | $0 | The same: computations follow games and betting lines, not fans | None |
| 100x fans | $0 | The same | None |
