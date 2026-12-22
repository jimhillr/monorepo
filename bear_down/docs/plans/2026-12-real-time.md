# Plan: Bear Down in real time

- Status: proposed (2026-12-06); phase 1 ships with this plan
- Decision: [0015](../decisions/0015-live-data-apart-from-the-simulation.md)
- Builds on: [0001](../decisions/0001-static-site-rebuilt-weekly.md) and
  [0009](../decisions/0009-cloudflare-pages-nightly-cd.md) (a static site
  rebuilt nightly), [0006](../decisions/0006-nflverse-data.md) (nflverse
  results) and [0011](../decisions/0011-any-team.md) (any team)
- Issues: the "Real time" epic in [issues/](../../issues/README.md)

## Why

Jim, 2026-12-06: "Lets start to think about how we can make our app more
realtime as things change to make it more engaging with a goal of a fan
needing no other site than ours to be a fan. While a game is going on, we
should be doing re-deploys with score updates as rapidly as possible. To
do this, our architecture may be wrong and we likely don't need to run the
whole simulation just to update realtime scores/data."

He is right about the architecture. Today the page has one clock, and it
is the slowest one we own.

## Where we are (measured 2026-12-06)

- **One path for everything.** A score reaches the page only through a
  full build: download nflverse `games.csv`, simulate, bundle the app,
  run CI and deploy. That ran once a night
  ([Weekly CD](../../../.github/workflows/weekly-cd.yml)).
- **The build takes about 20 minutes.** The last nightly Bear Down job ran
  from 18:52 to 19:12 UTC on 2026-12-05. One team's guide takes 82 seconds
  on one core (100,000 seasons, replayed with each result of each of the
  week's 13 games, plus the "why" measurements), and the build makes 32 of
  them plus every past week for the archive.
- **The source has no scores in progress.** During today's 1:00 PM games,
  `games.csv` held Thursday's final and blanks for every game under way.
  It only ever gets finals, some time after a game ends.
- **The page knows the clock, not the game.** A game shows "In progress"
  for four hours after kickoff and then "Played", worked out in the
  browser from the kickoff time. It never shows a score until the next
  build.

So a fan watching on Sunday sees nothing change for up to 20 hours, and
has to keep a scores site open beside ours.

## The design: three loops, each at its own speed

The mistake is one loop. Scores, odds estimates and the full simulation
change at very different rates and cost very different amounts, so each
gets its own path, and none of them waits for another.

| Loop | What it carries | How often it changes | Where it runs | Reaches the page by |
| --- | --- | --- | --- | --- |
| **Live** | Score, quarter, clock, possession, final or not, for each game | Every few seconds, in game windows only (about 15 hours a week) | One small Worker with one Durable Object, Bear Down's own | A small JSON file on our own origin that the page re-reads; pushed over a WebSocket later. No deploy, no simulation. |
| **Estimate** | The team's odds "as things stand", the playoff picture if scores hold, which game matters most right now | As often as the live loop | The fan's browser, from the guide already on the page plus the live file | Nothing new is fetched. It is arithmetic on numbers we already published. |
| **Simulation** | The guide itself: every pick, swing and reason, for 32 teams | Only when a game goes final: at most about 16 times a week | The build, as today, made fast and run only when there is something new | A data-only redeploy from the same `main` commit |

```mermaid
flowchart LR
    subgraph Sources
      A[Live score source A]
      B[Live score source B<br/>cross-check]
      N[nflverse games.csv<br/>finals only]
    end
    subgraph Live loop: seconds
      DO[Durable Object<br/>one poller, alarms<br/>only in game windows]
      W[Worker<br/>/live/scoreboard.json]
    end
    subgraph Simulation loop: minutes
      CI[Game-day build on main<br/>runs when a game goes final]
      P[Static site<br/>guides for 32 teams]
    end
    subgraph Fan's browser
      Page[Bear Down page]
      Est[Estimate loop<br/>live odds, playoff picture]
    end
    A --> DO
    B --> DO
    DO --> W
    W -->|scores with their age| Page
    N --> CI
    W -.->|finals, ahead of nflverse| CI
    CI --> P
    P -->|guide, swings, reasons| Page
    Page --> Est
    Est --> Page
```

### The live loop

- **One poller.** A Durable Object fetches the scoreboard from the source
  about every 10 seconds while any game is live, and not at all
  otherwise: it reads the week's kickoff times and sets its next alarm
  for ten minutes before the next kickoff. A single poller keeps us
  polite to the source (360 calls an hour, however many fans are
  watching) and fits a keyed source with a rate limit. It uses alarms,
  not Cron Triggers: the account already uses 3 of the 5 free triggers,
  which is our whole budget
  ([free tiers](../../../standards/docs/free-tiers.md)).
- **Our own format.** The Durable Object turns the source's reply into a
  small file of ours (`bear-down-live/1`: for each game its nflverse id,
  state, scores, period, clock, possession and when the source last
  changed it; for the file, when we fetched it and from which source).
  The page never sees a vendor's format, so swapping sources changes one
  adapter. Parsing happens in the Durable Object, which has CPU time to
  spare; the Worker only hands out the finished bytes, well inside its
  10 ms.
- **Our own origin.** The page fetches `/live/scoreboard.json` from a
  Worker of Bear Down's own (product plane, nothing shared). The fan's
  browser never talks to a score vendor, so no third party learns who
  reads Bear Down. No cookies, no identifiers, no per-fan logs.
- **The page polls only when it should:** while a game is live, the tab
  is visible and the fan is online. The Worker's reply says when to ask
  again (15 seconds by default), so we can slow every page down at once
  when the day's budget runs short.
- **A hard daily budget.** Workers Free gives the whole account 100,000
  requests a day, shared with the merge gate, pane and every other
  Worker. The live Worker counts what it serves and stops at 30,000 a
  day: it then answers "paused until midnight UTC", the page says live
  scores are paused and falls back to today's kickoff clock. Bear Down
  can never take the gate down by being popular.

### The estimate loop

The guide already publishes, for every game this week, the team's odds
if the home team wins and if the away team wins. With a live score the
browser can do three honest things without any server:

- **Live odds.** Turn each live game into a win chance (score margin,
  time left, possession and the pregame line; a small model in
  `bear_down_core`, scored against past seasons like the rest of the
  model) and move the team's odds along the published swing. It is
  labeled an estimate, and the next full simulation replaces it.
  The model is in place and scored: `bear_down_core::live_chance`, in
  the [model scorecard](../model-scorecard.md#in-game-win-chances) (a
  Brier score of 0.127 on 2019 to 2025 against nflverse's 0.120, which
  also knows the down and field position). The page shows it as a
  "Live estimate" under the team's odds (`web/src/live_odds.rs`).
  A game with no betting line starts from the guide's own pregame
  chance; the estimate adds each live game's move, so games whose
  results interact are only approximated until the next simulation.
- **The playoff picture if scores hold.** The standings and tiebreaker
  code in `bear_down_core` has no I/O and is fast, so it can run in the
  page: "as it stands, the Bears are the 3 seed".
- **What matters right now.** Order the games by how much is still at
  stake in each: a blowout sinks, a one-score game in the fourth quarter
  that swings the team's odds rises to the top.
  In place on the guide (`web/src/live_odds.rs`, `by_stake`): a game on
  now ranks by its published swing times how uncertain it is now against
  kickoff, and shows how much of the team's odds it can still move (the
  expected move to the final whistle, `2p(1 - p)` of the swing). Each
  game on now has a "What if" tap with the team's odds if it goes the
  other way, the other live games as they stand, and where the team
  would be seeded then (`picture::what_if_line`).

### The simulation loop

The full simulation stays at build time
([decision 0001](../decisions/0001-static-site-rebuilt-weekly.md)): it
is far too heavy for a Worker (10 ms of CPU) or a phone (82 seconds a
team on a fast core). What changes is when and how fast it runs:

1. **Now (phase 1):** the same build, hourly while games finish, and
   only when a game the live guide lists has gone final.
2. **Next (phase 3):** only when a game has gone final, and in minutes:
   simulate the 100,000 seasons once and read all 32 teams' answers from
   them, instead of 32 separate runs; reuse the app bundle already built
   for the current `main` commit and regenerate only the data; take
   finals from our own live feed as soon as two sources agree, without
   waiting for nflverse (built 2026-12-22 as provisional odds for our own
   page; on once a second live source exists, see
   [live/README.md](../../live/README.md)).

A data refresh is still a deploy of the same `main` commit, so
`/version.json` keeps naming the commit and the deploy time
([deploy rules](../../../deploy/AGENTS.md)), and live deploys still come
only from `main`. The live loop involves no deploy at all.

## Trust: every number says what it is and how old it is

Trust comes first ([user trust](../../../standards/docs/user-trust.md)),
and a live page can mislead in new ways. The rules:

- **Three kinds of number, always labeled.** *Live* (a score from a
  named source, with its age), *Estimate* (worked out in the page from
  live scores) and *Simulated* (the guide, with when it was built and the
  latest final it includes, as BEAR-008 already requires).
- **Age is shown, not implied.** "Updated 8 seconds ago, from <source>".
  Past 30 seconds the page says **Delayed**. Past 2 minutes it takes the
  live scores down and goes back to "In progress", because an old score
  shown as current is worse than no score.
- **Final means final.** A game is final only when the source says so.
  When the second source disagrees on a final, the page says "Final,
  being checked" and the simulation waits.
- **An estimate never overwrites the guide.** Picks, swings and reasons
  change only when a simulation produced them.
- **Nothing about the fan leaves the page.** The live Worker gets a plain
  GET with no cookie and logs no address.

## Phases

Each phase stands alone and leaves the site working if the next never
ships.

| Phase | A fan sees | We build | Needs |
| --- | --- | --- | --- |
| **1. Game-day rebuilds** (this PR) | Finals reach the guide within about an hour or two on game days, not the next morning | [`bear-down-gameday.yml`](../../../.github/workflows/bear-down-gameday.yml): the existing build and deploy, hourly while games finish, skipped when no listed game has gone final (`bear_down stale`) | Nothing |
| **2. Live scores** | The score, quarter and clock on every game card, updating every 15 seconds, with their age and source; the header shows the team's own game | The live Worker and its Durable Object, the source adapters, `bear-down-live/1`, the page's poller and the freshness rules above | The keyed vendor picked and signed off (below) |
| **3. Fast guide** | Picks and odds that include a final within about 5 minutes of the whistle | One simulation for all 32 teams, a data-only redeploy, started only when a game has gone final, finals taken from the live feed | Phase 2 for the trigger; the speed-up is independent |
| **4. The live picture** | Live odds for the team, the playoff picture if scores hold, games ordered by what matters now, and "what if" taps on any game | The in-game win chance model with its scorecard, standings in the page, the estimate labels | Phase 2 |
| **5. Push and game detail** | Scores that arrive within a second or two, scoring plays and drives, and opt-in alerts ("Packers lose: your playoff odds are up 4 points") | A WebSocket from the Durable Object (hibernating, so idle connections cost nothing), play detail in the feed, Web Push with consent | Phase 2; the alerts need phase 3 or 4 for their numbers |
| **6. Nothing else to open** | Injuries, team stats, standings pages and the week ahead, each with its source and date | [Decision 0018](../decisions/0018-what-a-fan-needs-beyond-the-guide.md) on what we show and from where, then one issue per section | Jim's choices on scope |

Phase 1 is deliberately plain: it changes no architecture and uses only
what exists, so it can ship today. Its ceiling is the build time and
nflverse's lag, which is why phases 2 and 3 exist.

### What still sends a fan elsewhere, and when we close it

| A fan leaves us for | Closed by |
| --- | --- |
| The score of a game in progress | Phase 2 |
| "Did that result help us?" right after a game | Phases 3 and 4 |
| Standings and the playoff picture | Phase 4 |
| Play by play, who just scored | Phase 5 |
| Injuries, stats, the week ahead | Phase 6 |
| Where to watch and what it costs | Already here ([BEAR-013](../requirements.md#bear-013-the-cheapest-way-to-watch-every-game)) |
| Video highlights, photos, team logos | Not planned: all licensed, and [decision 0012](../decisions/0012-team-colors.md) already keeps logos off the page |
| News and columns | Not planned: no headlines either ([decision 0018](../decisions/0018-what-a-fan-needs-beyond-the-guide.md), Jim 2026-12-13) |
| Chat with other fans | Not planned: moderation is a real hazard to users and nobody would run it |
| Betting and fantasy | Not planned |

## Live score sources

No source of NFL scores is both free and licensed for display, so this
was the plan's one real decision for Jim, who chose seat A shown and seat
B checking finals (2026-12-06, decision 0015). It follows the
[vendor standard](../../../reliability/docs/vendor-redundancy.md): three
seats behind one port (the `bear-down-live/1` file).

| Seat | Source | Cost now, 5x, 100x | State |
| --- | --- | --- | --- |
| SaaS A | BALLDONTLIE's NFL Games endpoint on its free plan: score by quarter and status, "updated in real-time" while games are on, 5 requests a minute, key in the Worker secret `BALLDONTLIE_API_KEY`. Its terms allow display with no credit, but not reselling as a sports-data API. One poller every 15 seconds in game windows: 240 calls an hour. Replaced ESPN, whose terms forbid our use (decision 0015, "ESPN dropped"). | $0 now, at 5x and at 100x (one poller whatever the fans); $9.99 a month for 60 a minute if ever needed | `designed`; Jim signed it off, 2026-12-12 |
| SaaS B | None on for now: nflverse checks finals in the build. Named if a second live seat is wanted: TheSportsDB Small Business (scores every 2 minutes; sponsorship counts as commercial use there). | $20 a month if turned on | `named` |
| Self-hosted | What the page does today: finals from the nflverse file through the build, and "In progress" from the kickoff clock. No live score, but no vendor either. The page falls back to it whenever the live feed is paused, stale or down. | $0 | `on` |

**Terms read first-hand, 2026-12-12.** ESPN.com's Terms of Use are
[Disney's](https://disneytermsofuse.com/english/) (last updated 2024-05-24),
which forbid accessing, monitoring, copying or extracting their products
"using a robot, spider, script, or other automated means", including to
build "any collection of data": our poller would do that, so ESPN is out
([decision 0015](../decisions/0015-live-data-apart-from-the-simulation.md#espn-dropped-2026-12-12))
and seat A goes to a keyed API whose terms allow display. BALLDONTLIE's
[terms](https://www.balldontlie.io/terms) (2026-10-20) allow any lawful
use of its data, display included, with no approval or credit, but forbid
offering it as a substitute sports-data API (so the paid API could never
resell its scores). Its free plan has the NFL Games endpoint (status, score by quarter,
"updated in real-time for games currently in progress") at 5 requests a
minute; ALL-STAR is \$9.99 a month for 60. API-Sports' site refuses the
agents' cloud sandbox, so its terms are still unread.

The wider survey, also first-hand on 2026-12-12 (Jim asked for it):

| Source | Allowed for us? | Cost for live NFL scores |
| --- | --- | --- |
| NFL.com | No: its [terms](https://www.nfl.com/legal/terms/) allow "individual non-commercial and informational purposes only" and forbid robots that harvest it for a commercial purpose; it offers no scores widget | n/a |
| ESPN | No: Disney's terms, above; no embed (its pages only allow ESPN, ABC and Disney sites to frame them) | n/a |
| BALLDONTLIE | Yes, display with no credit | \$0 (5 a minute), \$9.99 a month (60 a minute) |
| TheSportsDB | Yes on a paid plan: the free API is for development only, and sponsorship counts as commercial use, which needs Small Business; no attribution needed | \$20 a month, scores every 2 minutes |
| MySportsFeeds | Yes, commercial license | From \$39 a month without live access; live is priced on request |
| SportsDataIO | Only under a license from sales; trial data is deliberately scrambled | On request |
| Sportradar | Only under a license from sales after a 30-day trial | On request |
| API-Sports | Unknown: its site refuses the sandbox | 100 calls a day free, per third parties |

Paid feeds (Sportradar, SportsDataIO) are the only licensed route. They
cost hundreds of dollars a month and stay out until revenue covers them;
the [paid live API](../../issues/paid-live-predictions-api.md) is where
that would be decided.

Scores are facts, and we show them plainly with their source named. That
is an engineering judgment, not legal advice. Two lines we hold: the
free site never charges for scores, and the paid API on the roadmap
never resells a score that came from an unlicensed source.

The cloud sandbox agents work in can't reach `site.api.espn.com`, so
phase 2 develops against recorded fixtures and proves the adapter in CI
on a GitHub runner, which can.

## Alternatives considered

- **Redeploy the site every minute with scores baked in** (the literal
  ask). A deploy takes 20 minutes today and a couple at best, the source
  has no scores in progress, and it ties data to deploys. Kept only for
  the guide, where a redeploy a few times a game day is the cheapest
  thing that works.
- **The browser asks the score vendor directly.** No server and no
  limits, but every fan's address goes to a third party we don't
  control, and the page breaks whenever their format changes. Rejected
  on trust.
- **A Cron Trigger writing to Workers KV.** We have no Cron Trigger
  budget left, a trigger can't fire more than once a minute, and KV's
  free plan allows 1,000 writes a day against the 3,960 a Sunday needs.
- **R2 with the CDN in front.** Reads would be free and unlimited, but
  R2 needs a payment method and bills past its allowance, so it stays on
  hold ([free tiers](../../../standards/docs/free-tiers.md)).
- **Serve the guides from a Worker instead of static files.** Every page
  view would then spend a Worker request; static files are free and
  unlimited.
- **Simulate in the Worker or in the browser.** 10 ms of CPU, and 82
  seconds a team, respectively. Phase 3 may make the browser possible
  later; nothing depends on it.

## Cost at scale

Bear Down shares nothing with other projects except the Cloudflare
account's daily allowances, so the scale that matters here is fans. "5x"
and "100x" below are five and a hundred times the fans, alongside five
and a hundred times the projects sharing the account. We have no traffic
figure in the repo; "now" assumes up to about 40 fans watching at once.

| Scale | Money | What binds | Build effort |
| --- | --- | --- | --- |
| Now (about 30 projects, up to about 40 fans at once) | $0. Workers Free: about 30,000 of the account's 100,000 requests on a full Sunday at the cap, usually far less. Durable Object: about 4,000 alarms and under 5,000 of 13,000 GB-s a day. GitHub runners: about 22 runs of 20 minutes a week, free on a public repo. | The live Worker's own cap of 30,000 requests a day: 125 fan-hours of 15-second polling | Phase 1 in this PR; phases 2 to 5 about 2 to 3 PRs each; phase 6 one PR a section |
| 5x (about 150 projects, about 200 fans at once) | $0. | Polling: 200 fans through one 3-hour game already need a 70-second poll to stay inside the cap, so phase 5's push (one request per fan per visit, not 240 an hour) becomes necessary, not a nicety. More projects also want a share of the same 100,000. | Bring phase 5 forward |
| 100x (about 3,000 projects, about 4,000 fans at once) | $0 with push, up to about 30,000 visits a game day inside the cap; past that, Workers Paid at $5 a month, which only Jim can turn on. The account's 100,000 requests would long since be the whole repo's limit, not Bear Down's. | Durable Object duration (13,000 GB-s a day keeps about two objects awake all Sunday, so about 60,000 open connections), then the request allowance | A decision on Workers Paid; sharding the Durable Object |

Nothing here is booked in the financial ledger: these are estimates.

## Downsides

- **The live source is unlicensed and undocumented.** It can change or
  block us without notice. The page then falls back to today's
  behavior, and the adapter is one file to fix or swap.
- **Anyone can spend our request budget.** A script hammering the live
  Worker uses the account's allowance even when we answer "paused". The
  30,000 cap protects the other Workers from Bear Down's own fans, not
  from abuse. A free rate limiting rule can stop that only once Bear
  Down's live Worker is on `bear-down-live.jimhillr.com`
  and off `workers.dev` (the host landed with the deploy on 2026-12-13;
  the rule and the `workers.dev` switch-off are steps 4 and 5 of
  [live-scores-service](../../issues/live-scores-service.md)).
- **Estimates can be wrong in public.** A live odds number that the next
  simulation contradicts costs trust. It is labeled, scored against
  past seasons before it ships, and never changes a pick.
- **More moving parts.** Bear Down goes from no backend to one Worker
  and one Durable Object, with the health endpoints, load eval, threat
  model entry and isolation guide that brings.
- **A rebuild waits for the hourly check.** Each game-day run first asks
  whether a game the live guide lists has gone final (`bear_down stale`,
  a minute or two) and rebuilds only then, so quiet hours cost almost
  nothing; but a final still waits up to an hour for the next run, plus
  nflverse's lag, until phase 3 checks more often.
- **Durable Object alarms are a scheduled process.** They live in the
  Worker's code in the repo, and phase 2 adds them to the schedule
  inventory so they aren't a hidden cron.
