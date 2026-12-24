# Plan: the cheapest way to watch every game

- Status: proposed (2026-12-05)
- Requirement: [BEAR-013](../requirements.md#bear-013-the-cheapest-way-to-watch-every-game)
- Builds on: [0001](../decisions/0001-static-site-rebuilt-weekly.md) and
  [0009](../decisions/0009-cloudflare-pages-nightly-cd.md) (a static site
  rebuilt nightly), [0006](../decisions/0006-nflverse-data.md) (nflverse
  schedule), [0011](../decisions/0011-any-team.md) (any team) and the
  kickoff times in [#1146](https://github.com/jimhillr/monorepo/pull/1146)
- Issues: the "Cheapest way to watch" epic in [issues/](../../issues/README.md)

## Why

Jim, 2026-12-05: "a really cool feature would be some place on the site
where it calculates the minimum cost to watch all of your teams games at
home. With games being on different stations and streaming etc..., we
should calculate the minimum cost to watch them all via minimal
subscriptions."

A team's season is spread over a dozen outlets: CBS and FOX on Sunday
afternoons, NBC on Sunday night, ESPN on Monday, Prime Video on Thursday,
Netflix on Christmas, and NFL Network and the odd one-off. Fans pay for
more than they need because nobody adds it up per team and per month.

## The answer depends on where the fan lives

The NFL's local-market rule decides most of it. Every game on cable or a
streamer is also shown over the air by a local station in **both teams'
home markets** (Prime Video's Thursday games on a local station, ESPN's
Monday games on ABC or a local station, and so on). Sunday afternoon CBS
and FOX games are regional, and the home team's market always gets its
team's game.

So the page asks a fan one thing and nothing else. Jim, 2026-12-05: "We
should have a selector for in-market out-of-market which a description for
each team where that market resides. I don't want users putting in their
address." No address, ZIP code or location is ever asked for or detected,
and nothing is stored but the answer, in the browser. Jim, 2026-12-05: "I think
we should assume people aren't using antenna", so the plan never counts one:

- **In market or out of market:** a two-way selector. Beside it, the
   team's market in plain words, so a fan can tell which they are, for
   example "The Bears' home market is the Chicago TV area: Chicago and its
   suburbs, northwest Indiana and the Illinois counties around it. If your
   local CBS and FOX stations are Chicago's, you're in market." A team
   with a wider home territory says so (the Packers' covers both Green
   Bay and Milwaukee).

The 32 descriptions live in `bear_down/data/watch/markets.toml`, one
entry per team with its market's name, the plain description and a dated
source, checked with the prices.

| Fan | Typical answer |
| --- | --- |
| In market | The cheapest mix of streamers that carry the local CBS, FOX and NBC stations (Paramount+, FOX One, Peacock) plus the national-only streams the local station doesn't replace on a streamer (Prime Video, ESPN, Netflix), or one live-TV service when that is cheaper. |
| Out of market | NFL Sunday Ticket for the Sunday afternoon games (out-of-market only, sold for the season), plus the national packages, or one live-TV service when that is cheaper. |

A Bears fan in Denver may still catch some Sunday games on their own CBS or
FOX station when it picks the Bears game, but that is decided week by week
and isn't promised, so the page counts it as "maybe" and never relies on it.

## Data

### Who shows each game

Every game gets a list of **outlets**: a channel (`CBS`, `FOX`, `NBC`,
`ABC`, `ESPN`, `NFLN`) or a stream (`PRIME`, `NETFLIX`, `YOUTUBE`, `PEACOCK`,
`SUNDAY_TICKET`), each with a reach: `national`, `regional` (the Sunday
CBS and FOX games) or `home-markets` (the local simulcast of a streaming
or cable game).

nflverse `games.csv` has no network column, so the broadcaster comes from
two places, both committed and both Rust:

1. **A rule** for Sunday afternoon games (kickoff from #1146's `gametime`
   and `weekday`): CBS carries the game when the road team is in the AFC,
   FOX when it is in the NFC. That covers about two thirds of the season.
2. **A season file,** `bear_down/data/broadcasts/<season>.toml`, for
   every game the rule doesn't decide (all prime time, holiday,
   international and streaming games, and the cross-flexed Sunday games),
   keyed by nflverse `game_id`, with the source and the date it was
   checked:

   ```toml
   [[game]]
   id = "2026_17_DEN_KC"
   outlets = ["NETFLIX"]
   source = "https://operations.nfl.com/..."
   checked = "2026-12-05"
   ```

   It holds about 90 games a season. An agent fills it at the schedule
   release in May and after each flex announcement (12 days before a
   game), as a normal PR.

This follows the [vendor standard](../../../reliability/docs/vendor-redundancy.md)
with no vendor to pay:

| Seat | Source | Cost now, 5x, 100x | State |
| --- | --- | --- | --- |
| Self-hosted | The rule plus the committed season file | $0 | `designed` (this plan) |
| SaaS A | ESPN's public scoreboard JSON (`site.api.espn.com`), which lists each game's broadcasts, as a nightly cross-check only | $0 | Out since 2026-12-12: Disney's terms forbid automated access ([decision 0015](../decisions/0015-live-data-apart-from-the-simulation.md#espn-dropped-2026-12-12)) |
| SaaS B | NFL.com's published schedule pages | $0 | Out since 2026-12-12: its terms allow only individual non-commercial use (decision 0015) |

No SaaS seat is filled now, and none will be while Jim keeps to free
sources (2026-12-22: "free sources only ... No paid source"). On
2026-12-22 the free sources whose terms allow an automated nightly check
were read for a per-game network, and none carries one:

- **BALLDONTLIE** (already in use for live scores): its NFL game has the
  teams, date, week, season, status, venue, summary and scores, and no
  broadcast or network field.
- **nflverse schedules** (already the guide's schedule): `games.csv` has
  kickoff, stadium, roof, lines and coaches, and no network column.
- **Wikipedia** (CC BY-SA): its prime-time results lists name the network
  for Thursday, Sunday and Monday night games only, not each game, and
  not the Sunday afternoon cross-flexes this file records.

So the cross-check to-do was closed. The season file stays checked by
hand when the league announces a flex (weeks 16 and 17 on 2026-12-23, from
Wikipedia's season and team articles), and the
[freshness evals](../watch-freshness-json.md) still catch a game that
nothing gives an outlet (`games_without_outlet`), such as week 18 before
its slots are added.

Paid listing feeds (Gracenote, SportsDataIO) were left out: they cost
hundreds of dollars a month and the free sources cover a schedule that
changes only at flex time.

### What each service costs

`bear_down/data/watch/services.toml` lists every offer with what it
carries, how it bills and a dated source:

```toml
[[offer]]
id = "prime-video"
name = "Prime Video"
carries = ["PRIME"]
price_cents = 899          # standalone, with ads
period = "month"           # month (30 days, cancel any time) or season
source = "https://www.amazon.com/..."
checked = "2026-12-05"
```

Offers that carry several outlets are listed once with all of them (a
live-TV service carries CBS, FOX, NBC, ABC, ESPN and NFLN). Prices are
before tax, with ads, without free trials, student plans or promotions,
and the page says so. Starting figures, from secondary sources found
2026-12-05 that the first phase checks against each vendor's own page:

| Offer | Carries | Price | Source to verify |
| --- | --- | --- | --- |
| NFL Sunday Ticket (YouTube) | Out-of-market Sunday afternoon games | $240 a season for new users ($378 returning, as a YouTube TV add-on), lower late in the season | [Lilach Bullock](https://www.lilachbullock.com/nfl-sunday-ticket-price/) |
| YouTube TV | CBS, FOX, NBC, ABC, ESPN, NFLN | $82.99 a month | [Streaming prices 2026](https://howply.com/blog/streaming-subscription-prices-2026/) |
| ESPN Unlimited | ESPN, ABC, NFLN | $29.99 a month | [SlashGear](https://www.slashgear.com/1956269/what-is-espn-unlimited-price-how-much-cost-what-included-new-service) |
| FOX One | FOX | $19.99 a month | [Fortune](https://fortune.com/2025/08/11/espn-fox-sports-streaming-bundle-disney-price/) |
| Peacock Premium | NBC, PEACOCK | $12.99 a month | [Streaming prices 2026](https://howply.com/blog/streaming-subscription-prices-2026/) |
| Paramount+ Essential | CBS | $8.99 a month | same |
| Prime Video | PRIME | $8.99 a month (included with Prime) | same |
| Netflix Standard with ads | NETFLIX | $8.99 a month | same |

## Finding the cheapest set

This is a weighted set cover over time: choose subscriptions, each
covering a stretch of days, so that every game the fan wants is on at
least one of them, at the least total price.

- **Candidates.** A monthly offer is a 30-day pass that can start on any
  game day (a fan subscribes the day of the game and cancels before it
  renews). A season offer is one pass for the whole season. No offer is
  free: the fan is assumed to have no antenna.
  With about 20 games, 10 offers and 20 start days that is at
  most a few hundred candidates.
- **Exact, not greedy.** Dynamic programming over which games are still
  uncovered: always branch on the earliest uncovered game and try only
  the passes that cover it. With 17 to 21 games that is at most 2^21
  states and in practice a few thousand, well under a millisecond in a
  release build. A greedy cover can overpay by a whole month, so it
  isn't used. Ties go to fewer subscriptions, then fewer services.
- **Output.** The total, and a plan in date order: "Sep 10: Prime Video,
  cancel by Oct 9 ($8.99), covers 2 games", with each game's outlet. It
  also says what the next cheapest plan costs if it is within $10, so a
  fan can choose convenience.
- **Rest of season.** The nightly build counts only games not yet played,
  so in December the answer is about December and January. Playoff games
  are left out until their network is known (a later phase).

The solver lives in `bear_down_core` (no I/O, unit-tested with small
hand-checked seasons, and a property test that it never costs more than
a greedy cover). The CLI runs it for every team and both answers to
the market question (32 x 2 = 64 solves a night) and adds a `watch`
section to each team's JSON ([rooting-json.md](../rooting-json.md)).
The page only shows the result; nothing runs in the browser but the
choice of which of the two answers to show.

## Flexed games

Jim, 2026-12-05: "some games can flex so our cost calculator should have
some way to assess that risk..maybe see what games were flexed in the
last to build a model of if games would flex and build that into the
cost estimator."

The league can move a game to another window late in the season, and so
to another outlet. The rules as published for recent seasons (checked
2026-12-05 on the [NFL's flexible scheduling page](https://www.nfl.com/news/flexible-scheduling-procedures)
and [NBC Sports' 2025 explainer](https://www.nbcsports.com/news/nfl-flex-schedule-2025-when-can-the-nfl-start-flexing-games-snf-mnf-and-tnf-flex-rules-explained)):
Sunday night (NBC) in weeks 5 to 17, at most two in weeks 5 to 10,
announced at least 12 days ahead (6 days late in the season); Monday
night (ESPN) in weeks 12 to 17, 12 days ahead; Thursday night (Prime
Video) at most twice in weeks 13 to 17, about 21 days ahead; and week 18
set only after week 17. Phase 5 rechecked them on 2026-12-21 for the
2026 season: unchanged (the NFL's 2026 procedures page, and NBC's
stations for the notice periods: 12 days for Sunday night through week
13 and 6 days after, 12 for Monday, 21 for Thursday). `Window` in
`core/src/watch/flex.rs` holds them.

What a flex costs a fan depends on where the game goes:

- **Into or out of Sunday night** moves a game between CBS or FOX and
  NBC. It costs nothing when the plan already has both
  networks; otherwise it can add one. Out of market it can save money (a Sunday Ticket game becomes a free NBC game).
- **Into Monday or Thursday night** can add a subscription: ESPN or Prime
  Video for that game, unless the plan already covers that day.
- **Week 18** is unknown until a week ahead; any outlet is possible.

### The model

1. **History.** `bear_down/data/flex/history.csv` lists every flexed game
   since Sunday night flexing began in 2006: season, week, nflverse
   `game_id`, the window it left and the one it went to, the announcement
   date and a source, and the game it replaced and where that went. nflverse's `games.csv` keeps only the final slot,
   so the rows come from the league's announcements, entered by an agent
   and checked the same way as the broadcast file.
2. **Chance of a flex.** For each remaining game and each window it could
   move to, a probability from that history: the base rate for its week
   and window, adjusted by how much the game matters. Flexed-in games are
   ones with playoff stakes, and our simulator already knows each team's
   playoff odds, so the stakes come from it for free. Start with base
   rates by week and window times a stakes factor fitted on past seasons;
   move to a logistic model only if it scores better.
3. **Checked like the Elo model.** The model is fitted on seasons up to
   one year and scored on the next, with a Brier score against "always
   the base rate", the same way [elo-tuning.md](../elo-tuning.md) checks
   win probabilities. An eval keeps it from getting worse.
4. **Into the estimate.** Flexes are announced 6 to 21 days ahead, and
   monthly plans can be bought on the day, so a fan can react. The
   estimate is therefore the cheapest plan for the schedule as it stands,
   plus the expected cost of reacting: for each game and window,
   chance of the flex times what it would add to that plan (zero when an
   outlet already in the plan covers it). The page shows both, for
   example "$47.97 for the schedule today, about $3 more expected from
   flexes", and names any game with a real chance (over 10%) of moving
   to an outlet the plan lacks: "Bears at Packers, week 16: 30% chance it
   moves to Thursday on Prime Video (+$8.99)". (Changed 2026-12-22: the
   page shows the worst case and plain odds instead, see "What landed".)
5. **Robust option.** When the expected flex cost is close to a
   subscription's price, the solver also reports the plan that covers
   the likely flexes up front, so a fan can pick certainty over the
   lowest expected cost.

### What landed (2026-12-21)

Everything above is in `bear_down_core::watch` (`flex.rs`, `flex_risk.rs`),
the CLI writes it as `flex` on each cheapest plan
([format](../rooting-json.md#the-cheapest-way-to-watch)), and the page
shows the expected cost, the warnings and the robust plan. Choices made:

- **Base rates by band of weeks**, not single weeks: Sunday night 5 to 10,
  11 to 13 and 14 to 17, Monday 12 to 17, Thursday 13 to 17. A flex a
  season per window is too few to learn each week.
- **Stakes** are the smaller of the two teams' playoff odds two weeks
  before the game, in four bins (0.25, 0.5, 0.75); each bin's factor is
  the flexes seen over those the base rate expects, with one flex of
  prior weight. Candidates are the week's games where they were
  scheduled: every Sunday afternoon game (flexed ones put back) for
  flexes in, and every Sunday, Monday or Thursday night game (replaced
  ones put back; never Thanksgiving night) for moves out.
- **The robust plan** covers every move over 10% that adds a cost or loses
  a game from the plan as bought, and is
  shown when it costs at most twice the expected flex cost more.
- **Flexes out of a night window** (added 2026-12-22). Each flex in takes
  the place of the game scheduled in that window, which moves to a
  Sunday afternoon on CBS or FOX: 25 games in 2014 to 2025, 23 out of
  Sunday night and one each out of Monday and Thursday night.
  `history.csv` names each one (`replaced`, `replaced_to`), and the model
  learns the chance a scheduled night game is moved out the same way as
  the chance in: a base rate by window and band, times a stakes factor
  (low-stakes games are the ones moved). The network follows the Sunday
  afternoon rule (CBS when the road team is AFC), except that 8 of the 25
  went to the other one, so the model splits the chance by that share.
  Re-planning for the move rarely costs more: run through the solver for
  both teams' fans in and out of market (100 plans), 9 cost more ($7.00
  to $19.99 in market, Sunday Ticket once out of market) and 80 cost less,
  since the night outlet was no longer needed. Jim (2026-12-22) asked for
  it anyway: "Dont assume a user will buy everything we say to. they are
  using the information to buy the most economical option.. so most games
  for [minimum] cost. ... If a game gets flexed they might lose a game they
  were counting on watching if they didn't purchase a particular
  streaming service." So every move, in or out, also says whether the
  plan as bought (its passes and the days they run) would still show the
  game, and the page names a likely move that loses it even when
  re-planning would cost nothing more: "about 20% chance it moves to
  Sunday afternoon on FOX, which your plan doesn't show (+$7.00 to keep
  it)". Plans built for the most games at the least money, rather than
  every game, landed next: see "Most games for the least money" below.
- **Worst case and plain odds, not an average** (2026-12-22). Jim, on the
  live page's "About $0.11 more expected from flexes": "I think you are
  using averages but in any given season a game could cost a user the
  full price of a streaming service right?" A fan lives one season, so
  the page no longer shows the expected cost. It says how many of the
  fan's games could move to a service the plan doesn't cover and the
  most that would cost if every one did ("2 of your games could move to
  a service this plan doesn't cover. If both did, up to $28.98 more"),
  then lists each move better than 1 in 20 (was 10%) with its odds ("a
  1 in 5 chance it moves to Sunday afternoon on FOX, which your plan
  doesn't show (+$7.00 to keep it)"). `expected_cents` stays in the JSON
  for the robust plan's rule. Sunday afternoon cross-flexes between CBS
  and FOX are below.

The history in `data/flex/history.csv` was started from news reports found
by search, then checked on 2026-12-22 against the "Scheduling changes"
section of Wikipedia's season articles (CC BY-SA 4.0; NFL.com is out, its
terms allow only personal use): two networks were fixed and the 2006 to
2014 seasons added. `data/flex/seasons.toml` marks 2014 to 2025 complete:
from 2014 Sunday night could take flexes from week 5, as the model
assumes. A season's last-week Sunday night game, picked rather than
flexed (week 17 through 2020), isn't a flex, so the model leaves those
weeks out. On those 12 seasons (100 simulations a week) the model of
flexes in scores 0.01193 against the base rate's 0.01207 (1,719 chances),
and the model of moves out 0.0971 against 0.1123 (161 chances). Sunday
night takes about 0.4% of Sunday afternoon games a week in weeks 5 to 10,
2.0% in 11 to 13 and 2.7% in 14 to 17; Monday night 0.5% and Thursday
night 0.6% since 2023. Games where both teams are at 25% or better to
make the playoffs are 1.9 to 2.8 times as likely, and games below that a
third as likely. A scheduled Sunday night game is moved out about 4% of
the time in weeks 5 to 10, 22% in 11 to 13 and 30% in 14 to 17 (Monday
night 5%, Thursday night 8%), about 1.8 times that when either team is
below 25% to make the playoffs and a fifth to a half of it otherwise. The
guide shows the flex estimate from the first build with this history.

### Cross-flexes between CBS and FOX (2026-12-22)

Jim, 2026-12-22: "Can a game be flexed across services? What are the
rules for flexing". Yes. Each move below changes the service a game is
on (from Wikipedia's "<year> NFL season" articles, CC BY-SA 4.0, and the
rules above):

| Move | Service after | Weeks | Notice |
| --- | --- | --- | --- |
| Sunday afternoon into Sunday night | NBC / Peacock | 5 to 17 | 12 days, 6 from week 14 |
| Sunday afternoon into Monday night | ESPN | 12 to 17 | 12 days |
| Sunday afternoon into Thursday night | Prime Video | 13 to 17, at most 2 | 21 to 28 days |
| The night game it replaces, out to a Sunday afternoon | CBS or FOX | same | same |
| Sunday afternoon switched between CBS and FOX ("cross-flex") | the other one | 5 to 17 | not published; taken as Sunday night's |
| Week 18 | any | set after week 17 | about 6 days |

The 2023 article ("Changes to flexible scheduling rules") says that since
the 2021 media deals the league places Sunday afternoon games on either
network when it makes the schedule, regardless of conference, and that
CBS and FOX can each protect one game a week from being moved.

`data/flex/cross.csv` lists every in-season switch the "Scheduling
changes" sections name for 2014 to 2025: 33 games (18 CBS to FOX, 15 FOX
to CBS), 30 of them in 2014 to 2021 and 3 since 2022, all in weeks 6 to
17. Switches in a season's last week, when every game is placed late,
aren't listed. Wikipedia may miss some, so the rates are a floor. Per
team that is about one switched game every six seasons in 2014 to 2021
and one every 21 since 2022 (Bears, Colts and Jaguars the most, 5 each).

The model (`core/src/watch/cross_flex.rs`) is a base rate per Sunday
afternoon game for weeks 5 to 10 and 11 to 17, learned from the last 4
complete seasons with 100 games' weight at the rate over all of them, so a
band with no recent switch isn't called safe. Held out on 2016 to 2025 it
scores 0.01639 against one flat rate's 0.01659 (1,372 games). For 2026 it
says about 1 in 500 a week in weeks 5 to 10 and 1 in 63 in weeks 11 to 17.

On the page a switch is a move like the others (`SWAP` in the JSON): a
game over 1 in 20 gets its own line ("a 1 in 17 chance it's switched to
FOX, which your plan doesn't show (+$19.99 to keep it)"). Since none is
that likely today and one switch can still cost a whole month of a
service, the plan also gets one line at any odds, the worst case of a
single switch: "2 of your Sunday afternoon games could be switched
between CBS and FOX, about 1 in 63 each. If one is, this plan won't show
it: up to $19.99 more to keep it." Out of market, Sunday Ticket shows both
networks, so a switch costs nothing and no line shows.

Once a flex is announced it is just the schedule: the season file picks it
up (by hand until a cross-check source is found), and its row in
`data/flex/history.csv`, added the same day, settles the slot: no game that
week has a chance of moving into or out of that window any more
(`settled_slots` in `core/src/watch/flex.rs`, 2026-12-24). Before that only
the end of the league's notice period closed a slot, so for six days Lions at
Bears still had a 1 in 20 chance of moving to the week 17 Sunday night that
Broncos at Patriots had been given on December 22.

## Most games for the least money

Added 2026-12-22. Jim: "Dont assume a user will buy everything we say to.
they are using the information to buy the most economical option.. so
most games for [minimum] cost. We should probably add features to help
them do that and flex games matter."

**How the page asks.** It doesn't: no budget box and no slider, since
each would be one more thing to fill in, and a slider of services hides
that dropping one service can lose several games or none. Under the
total, a closed **Pay less, miss some games** lists up to four cheaper
plans, most games first, each the most games a fan can see for its
price: "$28.98 for 4 of 6 games: Paramount+ Essential and FOX One",
the games it misses, its subscribe-and-cancel steps, and the flexes
that could take one of its games. A fan who'd drop Peacock reads which
plan leaves Peacock out and what it misses, without a control to learn.

**How the solver finds them.** The same exact search over which games
are still uncovered, with one more branch at the earliest uncovered
game: skip it. Each state keeps the cheapest way to cover the rest for
every number of games skipped, so one search gives, for each number of
games, the cheapest plan that shows at least that many. The page lists
those cheaper than every plan that shows more (the frontier of games
against price), never one that buys nothing. With 17 games in September
that is at most 2^17 states of 18 prices each, a few milliseconds; in
December, with three or four games left, nothing. A test checks it
against the cheapest plan for every subset of a random season's games
(`core/src/watch/fewer.rs`).

**Flexes.** A cheaper plan buys fewer services, so a move is likelier to
take a game it shows. Each plan lists every move over 1 in 20 that the
plan as bought wouldn't show, with its odds and the cheapest pass that
would keep the game (`flex_losses`), worded like the full plan's
warnings. Re-planning costs aren't added: the fan chose to miss games,
and the warning says what keeping one would cost. A missed game that
moves onto a service the plan has is a bonus the page doesn't count.
Choosing among equal-price plans by flex risk is left for later: today
ties go to fewer subscriptions.

The CLI writes them as `fewer` on each cheapest plan
([format](../rooting-json.md#the-cheapest-way-to-watch)), and the
prerendered `watch.html` draws the same closed list (without the flex
lines, as for the full plan). Cost: nothing new to run; about 1 KB more
per team file, and the cost at scale below is unchanged.

## Keeping it right

A wrong answer costs a fan real money, so:

- Every price and every hand-entered broadcast shows its source and date
  on the page, with "check before you buy".
- An eval fails when any offer's `checked` date is over 45 days old in
  season, or when a game on the schedule has no outlet. A failing eval
  becomes an issue an agent works: no hidden scheduled job.
  Both are in `/watch-freshness.json`, which every build writes and two
  `cd` evals read, so Weekly CD checks them weekly
  ([format](../watch-freshness-json.md)).
- The ESPN cross-check (Jim, 2026-12-05: "Yes, as a cross-check only")
  was dropped on 2026-12-12 with ESPN itself, because Disney's terms forbid
  automated access ([decision 0015](../decisions/0015-live-data-apart-from-the-simulation.md#espn-dropped-2026-12-12)).
  Until a source whose terms allow it is found, a flexed game is caught
  only when someone rechecks the season file.

## Deals

Added 2026-12-14 for Jim's 2026-12-06 ask to "see if streaming services
have promotional deals that would reduce the cost and highlight that
somehow". The solver still counts list prices only: whether a fan gets a
deal depends on who they are (a new subscriber, an Amazon Prime or
Walmart+ member), which the page doesn't ask. So `data/watch/deals.toml`
lists deals a fan can count on, each naming the offers it applies to, with
its text, a `source`, `vendor_page`, a `checked` date and an `ends` date
when the vendor names one (a standing bundle or membership perk has
none). The CLI writes the deals open on the build day into the `watch`
section ([format](../rooting-json.md#the-cheapest-way-to-watch)), and
the full schedule lists, under **Prices**, each deal whose offers the
shown plan buys, never in the total. Sources are plain links: no
affiliate codes, no tracking, and only sources whose terms allow us to
link and quote a price. `/watch-freshness.json` lists in `stale_deals`
any deal checked over 45 days ago or past its end, and a `cd` eval fails
until it is rechecked or deleted.

## Phases

Each is one PR, after #1146 (kickoff times) lands, since the rule reads
its `gametime`.

1. **Broadcast data.** `Outlet` and `Reach` in `bear_down_core`, the
   Sunday rule, the 2026 season file for the rest of the regular season,
   `services.toml` with prices checked against each vendor's own page,
   and `markets.toml` with every team's market description. No visible
   change.
2. **The solver.** In `bear_down_core`, with tests; the CLI writes the
   `watch` section for every team.
3. **The page.** A "Watch every game" section under the guide: the in-market
   selector with the team's market description, the total, the dated plan and each game's channel, in the
   team's colors from [0012](../decisions/0012-team-colors.md).
   Playwright tests and phone screenshots; the user guide gains a "How to
   find the cheapest way to watch" section.
4. **Freshness evals.** The ESPN cross-check was dropped with ESPN
   (decision 0015); its replacement is an issue file.
5. **Flex risk.** The flex history file, the flex model in
   `bear_down_core` with its held-out Brier score eval, the expected flex
   cost and robust option in the solver, and the per-game flex warnings
   on the page.

## Cost at scale

| Scale | Money | What binds | Build effort |
| --- | --- | --- | --- |
| Now (32 teams, about 30 projects) | $0. No service; the answer is computed in the nightly build and shipped in the team JSON files. | About 2 KB more per team file; 64 solves add well under a second to the build | 5 PRs, then about one short agent run a month in season to recheck prices and flexes, and one a season to add the year's flexes to the history |
| 5x (about 150 projects) | $0. Nothing here is shared with other projects. | The same | The same |
| 100x (about 3,000 projects) | $0. | The same; Pages serves the same static files to any number of fans | The same |

## Downsides

- **Flex history is thin.** Sunday night flexes go back to 2006, but
  Monday and Thursday flexes only to 2023, a handful a season. Those
  windows start from the base rate alone and the page words their
  chances as rough ("about 1 in 10"), not precise.
- **Prices and deals change often**, and promotions (Sunday Ticket drops
  late in the season) aren't in the total, so it can be a little high.
  The page says the date and links the source, and lists the deals it
  knows beside the plan.
- **Regional Sunday coverage isn't modeled.** An out-of-market fan may
  see some games free on their own CBS or FOX station; the page says
  "maybe" for those but plans as if they won't.
- **Home market is self-reported.** A fan near the edge of a market may
  not know; the page explains it in one line with the team's city.
- **No automated check of networks.** With ESPN out, nothing compares
  the season file with a second source, so a flex is caught only when
  someone rechecks the file.
- **Naming services** is plain description (nominative use). No affiliate
  links and no tracking, in keeping with the site.
