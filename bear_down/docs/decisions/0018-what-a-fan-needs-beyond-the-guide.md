# 0018. What a fan needs beyond the guide, and where it comes from

- Status: Proposed; Jim chose all four sections (2026-12-13), and it is
  accepted by his approval of the pull request that adds it
- Date: 2026-12-13
- Adds to: [0006](0006-nflverse-data.md) (nflverse as the data source) and
  [0015](0015-live-data-apart-from-the-simulation.md) (live data apart
  from the simulation)
- Plan: [Bear Down in real time](../plans/2026-12-real-time.md), phase 6
  and the table
  ["What still sends a fan elsewhere"](../plans/2026-12-real-time.md#what-still-sends-a-fan-elsewhere-and-when-we-close-it)

## Context

Jim, 2026-12-06, set the goal of "a fan needing no other site than ours
to be a fan". Phases 1 to 5 of the plan bring the score, the result and
the playoff picture into the page. What still sends a fan elsewhere is
the rest of a fan's week: who is hurt, how the team and its players are
doing, the full standings, and what is coming up.

Bear Down is a static site built from nflverse files (decision 0006),
with one Worker for live scores (decision 0015). Its rules for sources
come from Jim: no option may break a vendor's terms (2026-12-12, which
put ESPN and NFL.com out), cost first, and every vendor dependency has
three seats ([vendor redundancy](../../../reliability/docs/vendor-redundancy.md)).

## Decision

Four sections, each built at build time into static pages on Bear
Down's own origin, each showing its source and how old it is (the
trust rules in the plan). None needs a new vendor, a key, a Worker or a
database.

| Section | What a fan sees | Source | How fresh |
| --- | --- | --- | --- |
| **Standings** | All eight divisions and both conferences' seeding, with the tiebreaker that decides each tie, and "in the hunt" or "eliminated" marks | Our own: `bear_down_core::standings` already ranks teams with the NFL tiebreakers (decision 0005) from the nflverse games file | As fresh as the last build: within about an hour of a final on game days now, minutes once the fast guide lands (phase 3). Phase 4 adds "if scores hold" |
| **The week ahead** | Every game of the coming week in kickoff order: time, line, our win chance, where to watch, and how much each game matters to your team | Our own data: the games file, the guide's swings and `data/watch`. It grows the schedule view (`?view=schedule`, BEAR-013) rather than adding a page | nflverse updates the schedule every 5 minutes in season, so flexed games reach the next build |
| **Injuries** | Your team's and its opponent's injury report: player, position, injury, practice participation and game status (Out, Doubtful, Questionable) | nflverse `injuries` release, which republishes the league's weekly injury reports | nflverse updates it daily at 07:00 UTC in season, so Friday's game statuses show by Saturday morning's build. Inactives announced before kickoff never reach it; the section says so |
| **Team and player stats** | Your team's season and game stats against the league, and its leaders in passing, rushing, receiving and defense | nflverse `stats_team` and `stats_player` releases | Nightly after game days, with stat corrections overnight Wednesday to Thursday |

Freshness figures are nflverse's own published
[data schedule](https://github.com/nflverse/nflreadr/blob/main/vignettes/articles/nflverse_data_schedule.Rmd),
read 2026-12-13.

### Seats

Following the vendor standard, each section that reads a new file has
three seats behind one port (a small file format of our own that the
build writes and the page reads, as `bear-down-live/1` does for scores):

| Seat | Source | Cost | State |
| --- | --- | --- | --- |
| Self-hosted | Our own computation (standings, week ahead) | $0 | `on` |
| Open data | nflverse releases (injuries, stats), [CC-BY-4.0](https://github.com/nflverse/nflverse-data) | $0 | `on` |
| SaaS | BALLDONTLIE NFL ALL-STAR: player injuries, team standings, player and team season stats, 60 requests a minute; its [terms](https://www.balldontlie.io/terms) (read 2026-12-12) allow display and forbid reselling as a sports-data API | $9.99 a month, which needs Jim's budget sign-off | `named`, off |

### What we leave out, and why

- **Video highlights, photos, player headshots and team logos.** All
  licensed by the NFL and its partners; decision 0012 already keeps
  logos off the page. nflverse roster files carry headshot links to the
  league's image servers: the build drops them.
- **News headlines.** Most NFL news sits behind terms that forbid
  automated collection (NFL.com and ESPN among them), and a list of
  links sends the fan elsewhere, which is the opposite of this goal. Not
  planned, unless Jim keeps it (the question below).
- **Chat with other fans.** Moderation is a real hazard to users and
  nobody would run it.
- **Betting and fantasy.** No odds to bet on, props or fantasy points,
  even though nflverse stats carry fantasy columns: the build drops
  them. The betting line stays only as an input to our win chances, as
  today.
- **Depth charts and full play by play.** Depth charts are a fantasy and
  beat-writer need; play by play beyond scoring plays is phase 5's
  scope.

### Rules for every section

1. Each section names its source and date in the page, and says when it
   is older than its expected update (BEAR-015's rule for scores).
2. A missing or late file never fails the build: the section says "not
   updated since" and the guide still ships.
3. The guide's first paint does not grow: sections are their own views
   or pages, held to the WEB-3xx budgets in
   [web.md](../../../standards/docs/web.md).
4. Only fields a fan reads are kept, so no headshot links or fantasy
   columns reach our files.

## Jim's choice (2026-12-13)

Asked which sections to keep, Jim chose option A, all four sections, over
the two from our own data only, all four plus headlines, and all four
from BALLDONTLIE paid. Each is one issue file in `bear_down/issues/`:
[standings](../requirements.md#bear-019-the-full-standings-in-one-place) (done),
[the week ahead](../requirements.md#bear-018-the-week-ahead-in-one-place) (done),
[injuries](../requirements.md#bear-020-this-weeks-injury-reports-in-one-place) (done) and
[stats](../requirements.md#bear-021-team-and-player-stats-without-another-site) (done). Headlines stay out.

## Options

| Option | Cost now | New sources | Fan still leaves for |
| --- | --- | --- | --- |
| **A. All four sections (chosen)** | $0 | nflverse injuries and stats files | News, video, chat, betting |
| B. Standings and the week ahead only | $0 | None | Also injuries and stats |
| C. All four plus news headlines with links | $0 if a lawful feed exists; each feed's terms read first | One or more news feeds | Every headline click |
| D. All four from BALLDONTLIE ALL-STAR instead of nflverse | $9.99 a month | A paid vendor | News, video, chat, betting |

## Cost at scale

Scales are monthly active users per product
([cost decision 0004](../../../cost/docs/decisions/0004-per-user-cost-estimates.md)).
Every section is static files served by Cloudflare Pages, whose static
requests and bandwidth are free and unmetered, so fans add no cost. The
build downloads two more nflverse files (a few MB each) per run.

| Scale | MAU | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 1,000 | $0 | Pages files per deployment (20,000 on Free): the sections add about 35 files (one page per team plus two) | About one session per section, so four |
| 5x | 5,000 | $0 | Same; fans don't change the file count | None more |
| 100x | 100,000 | $0 | Same; Pages static requests stay free. Only option D would cost, $9.99 a month, flat | None more |

Nothing here is booked in the financial ledger: these are estimates.

## Downsides

- **nflverse is a volunteer project.** It can lag, change a column or
  stop. Rule 2 keeps the guide shipping; the named SaaS seat is the way
  out.
- **nflverse's files are hosted as GitHub releases.** This is a third
  party's data on GitHub, already accepted in decision 0006, not our use
  of GitHub beyond a forge; the open-data seat moves if nflverse moves.
- **The injury report lags.** Daily updates miss the inactives list 90
  minutes before kickoff and late Saturday changes. The section dates
  itself and says what it can't see.
- **The league's own reports underlie the injury file.** The facts
  (who is listed, with what status) are not copyrightable, and we show
  them as facts with nflverse credited; we never collect them from the
  league's sites ourselves.
- **More to keep right.** Four sections with their own tests, evals and
  user-guide sections.
