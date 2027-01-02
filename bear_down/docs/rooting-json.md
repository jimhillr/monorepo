# rooting.json

The `bear_down` CLI writes `rooting.json`, the Bears' guide, and the web
page fetches it from the same origin at page load (decision 0001). With
`--teams-dir` it also writes every other team's guide in the same format,
as `teams/<team>.json` such as `teams/KC.json`, which the page fetches
when a fan picks that team (decision 0011). Everything below about "the
Bears" holds for the guide's team. The Rust types are in
`cli/src/rooting.rs`; change this file with them.

Probabilities are shares from 0 to 1. Teams are nflverse abbreviations, for
example `CHI`, `DET`, `GB`, `MIN`. Dates are `YYYY-MM-DD`.

| Field | Type | Meaning |
| --- | --- | --- |
| `generated_at` | string | When the guide was built, RFC 3339 UTC. |
| `season` | number | The season simulated. |
| `week` | number or null | The current week: the first with a game left, a playoff round's week included. Null once the season is over. |
| `round` | string or null | The playoff round the week is: `wild_card`, `divisional`, `conference` or `super_bowl`. Null in the regular season; missing in older files. |
| `simulations` | number | How many seasons were simulated. |
| `model` | string | The prediction model's version, `bear_down_core::MODEL_VERSION`: the day of the last change that moves a published number. The record keeps it with every prediction (BEAR-016). Missing in older files. |
| `inputs` | string | The inputs key: 32 hex digits hashing everything the numbers come from, so two guides with the same key have the same odds ([decision 0019](decisions/0019-odds-computed-on-events-served-by-the-api.md) point 1, `cli/src/inputs.rs`). It covers every game in `games.csv` as the simulator reads it (a new final, a corrected score, a moved betting line or a moved game each change it), `model`, the hash of the `bear_down/core` source the CLI was built from, and `simulations`. `bear_down stale` rebuilds exactly when the live guide's key differs from the key the inputs make now, or it has none. Every `teams/<team>.json` and archived week has its own. Missing in older files. |
| `simulator` | string | The first 32 hex digits of the hash of the `bear_down/core` source the CLI was built from, the same hash the inputs key covers. The record keeps it so `bear_down record score` can tell a simulator change from a new final. Missing in older files. |
| `provisional` | array of strings | The nflverse ids of games whose finals this guide took from our live feed, both live sources agreeing, before nflverse had them: a provisional guide, made only by the odds Container, kept apart in D1 and served only to our own site by `/v1/site/odds/<team>.json`, which says so under the guide ([decision 0019](decisions/0019-odds-computed-on-events-served-by-the-api.md) point 5). Its `inputs` is a provisional key. Left out of every guide built from nflverse alone. |
| `second_opinion_simulations` | number | How many seasons each second opinion simulated (a fifth of `simulations`), or 0 when none was run ([decision 0017](decisions/0017-second-opinions-on-each-pick.md)). Missing in older files. |
| `latest_game` | object or null | The latest game with a final score: `id`, `gameday`, `away`, `home`, `away_score`, `home_score`. Shows how fresh the data is (decision 0006). |
| `team` | string | The team the guide is for: `CHI` in `rooting.json`. Missing in older files, which are the Bears'. |
| `focus.record` | object | `wins`, `losses`, `ties`. (`focus` was `bears` in older files; the page reads both.) |
| `focus.division_lead` | number | Games ahead of the best rival in the team's division, by record alone (no tiebreakers; a tie counts half): positive is alone in first place, 0 is tied for it, negative is behind. |
| `focus.division_rival` | string | That best rival. |
| `focus.odds` | object | `playoffs`, `divisional_round`, `conference_game`, `super_bowl` (reached it), `champion` (won it). |
| `banner` | object or null | The celebration banner (BEAR-023), worked out every build from the current results, or null unless the team's most recent game (regular season or playoffs) was a win. `headline` is the score ("Bears win! Chicago 39, Lions 35."); `lines` holds up to two notes, all from results, the first that apply in this order: the next playoff round, a goal clinched since just before that week ("In the playoffs."), how many of its own wins clinch the next goal ("2 wins away from the NFC North."), the division race (clinched, alone in first or tied for it), a winning streak of three or more, and the record. `gameday` is the day of that win: the page shows the banner for three days from it, whatever other teams have played since. Missing in older files, which count from `latest_game`. The rules are in `cli/src/banner.rs`. |
| `games` | array | The current week's games still to be played, in schedule order: the regular-season slate, or the playoff round's games once nflverse lists their matchups. |
| `watch` | object | The cheapest way to watch the team's remaining regular-season games at home (BEAR-013), described below. Missing in older files and in archived weeks, and when no broadcast file covers the season. |
| `clinch` | object | What the team has clinched and still needs, from results and tiebreakers alone (BEAR-024), in the page's words. `goals`: first `playoffs`, then each better seed the team can still finish on, from the least to the most (`seed_6`, `seed_5`, `division` for the 4 seed or better, `seed_3`, `seed_2`, `seed_1`), with `title`, `state` (`clinched`, `open`, `out`), `value` ("Magic number 3"), `rivals` (`team`, `number`, biggest first), `number` (the 3 in it), `short` (the row's one line), `more` (a second line, when that leaves ways out) and the details behind its tap: `lines` (why one game takes 3 off, when that game alone isn't a way), `every` (every way to clinch it: `title`, `why` when one sentence says it, and `strength` when it wins a tie on strength of victory; left out when `short` says it all), `maybe` for the ways that could come down to strength of victory (`title`, `ways`, and `strength`, one list for each way with both teams' `team`, `now`, `low` and `high`) and `note`, what those numbers are. With more than 12 ways there are none of these, and `ways` has the shortest that clinch it this week under `ways_title`. `moves`: this week's games that have a side by the rules alone, with `id`, `root_for`, `decided_by` (`rules` when every goal agrees, `most_scenarios`, `reward` or `safety` when they don't, `strength` when it moves strength of victory only, `proven` when it moves neither and never hurts by proof), `line`, `note` (what is on the other side, when something is), `proven` and `depends` (what the proofs say of the pick, in words, when they do) and `scenarios`, one entry for each goal's side: `goal`, `root_for`, `by` (`numbers`, `strength` or `finishes`), `proof` (what is proven of that side over every finish: `never_hurts`; `depends`, a finish each way, which does not mean too close to call and is no reason to hide the pick; or `can_matter`; missing, or a value you don't know, means not proven) and, from three games left, `if_home_wins`, `if_away_wins` and `if_tied`, each with the goal's `value` after that result and the `rivals` numbers of the two teams playing (in the team's own game, of every rival). A line says "or a tie" only where `if_tied` is no worse than the picked result. `cannot_matter`: ids of this week's games proven unable to change the team's seed, whatever else happens (they can still change whom it would meet, and a tie that goes to points is set aside). `can_matter`: ids of the games proven able to, with no side in `moves`. A game in none of the three isn't proven either way. All of this starts once the team has three games left. `helps`: the same games without the `strength` ones, as `id`, `root_for` and `line`, for pages loaded before `moves`; it goes in a later release. `rule`: what a magic number is, when one is shown, and `rule_url`: a link to its definition. Not part of the inputs key; worked out again when a stored guide is exported, and for every archived week on every deploy. Missing in older files and the playoffs, and until something is certain or four games are left. |

In `clinch`, a goal's `maybe` has three more fields when a real finish shows
that the two teams can end exactly level on strength of victory: `level`, a
line for each of `ways` saying when they do (empty where they can't),
`schedule`, who strength of schedule then goes to and where it is now, and
`strength_of_schedule`, lists like `strength` for the ways that are sure to end
level, whose `strength` is empty.

`proven`, for the current week, has the sides proven to give the
team the better chance of winning the Super Bowl
([decision 0027](decisions/0027-a-pick-is-proven-from-stated-axioms.md)). Picks
and Schedule show these in place of the odds and of `clinch.moves`, whose
`line` stays as the reason when it takes the same side. `version` is
the version of the picks that gave the answers, like `4.0`
([decision 0030](decisions/0030-picks-have-versions-and-a-score.md)). Each of this
week's games without the team in them is in one of four lists. `sides`, from
the biggest swing to the smallest, has `id`, `root_for`, `by` (`every_finish`
when that win never gives the worse seed, whatever else happens, or `curve`
when it rests on the yearly win chances) and `swing`: at least how much the
win adds to the chance of winning the Super Bowl, in billionths, so 3,000,000
is 0.30 points. It is there for the order and can be zero or below for a side
right in every finish. `cannot_matter`, `not_proven` (the stated assumptions
don't settle a side) and `out_of_time` (the search stopped before it knew)
hold ids, and are left out when empty. Early in a season nearly every game is
in `out_of_time`, and the page shows its estimate. The answers of the odds API
don't have `proven`: the site's build adds it, and until then the page keeps the
`every_finish` sides and `cannot_matter` of the file before. `cannot_matter` can name games that
`clinch.cannot_matter` leaves out, since the two are separate proofs. `proven`
is missing when the yearly win chances aren't fitted for the season, and the
build's log then says so.

`proven_before` is the same thing from before the week's first game, in the
same shape, for the games in `played`: the page named those sides, so a
finished game is good or bad for them and not for the estimate in
`played[].champion`, which stands only for a game in `out_of_time`. It is
there once a game of the week has finished, and costs the build as much again
as `proven`. Right after a final the page keeps the one from the file before,
or that file's `proven` when the final is the week's first.

Each game has `id`, `gameday`, `gametime`, `away`, `home`,
`home_win_probability`, `odds_source` and one swing object per goal.
`gametime` is the kickoff, `HH:MM` in US Eastern time as nflverse lists it,
or `null` when the league hasn't set it; the page shows "Sun, Nov 29 ·
4:25 PM ET" and marks a game that has kicked off. Two corrections are made
to nflverse's slots first (`core/src/watch/slots.rs`): a moved game has the
new day and time from `data/broadcasts/<season>.toml` while nflverse still
lists the old ones, and a week 18 game has a null `gametime` while nflverse
lists the whole week at one placeholder slot (its `gameday` is then the
Sunday, and the page says "Jan 9 or 10, time not set"). Guides written
before `gametime` was added don't have it. `odds_source` says where
`home_win_probability` comes from: `line` (the betting line in nflverse's
`spread_line`) or `elo` (Elo ratings, for a game with no line yet). Guides
written before it was added don't have it. The page shows neither the
chance nor its source ([decision 0028](decisions/0028-only-what-can-be-checked.md)).

The swing objects:

- `champion`: the Bears winning the Super Bowl, what the list is ranked by (decision 0002).
- `playoffs`: the Bears making the playoffs.

Guides written before 2026-12-28 also have `nfc_north` here and
`nfc_north_divisional` at the top, for NFC North mode (decision 0007), which is
gone. The page doesn't read them.

A swing object has:

- `if_home_wins` and `if_away_wins`: the goal's odds after each result.
- `swing`: `if_home_wins - if_away_wins`; negative means root for the away
  team.
- `std_error`: the standard error of `swing` (null if nothing was
  simulated). The page uses it to apply its A/B arm's "doesn't matter" line
  with the CLI's rule, `bear_down_core::tier_against`
  ([fan feedback plan](plans/2026-11-fan-feedback.md)).
- `root_for`: the team to root for, or null for "doesn't matter". For the
  Super Bowl and playoff goals a pick needs a clear direction (more than two
  standard errors) and a swing that isn't confidently under 0.05 points
  (BEAR-005).
- `firm`: whether the pick is firm: there is one (`root_for` isn't null),
  second opinions were run and `flips_under` is empty. Missing in older
  files, which ran none; the page shows their picks as firm.
- `flips_under`: for a swing clear of noise (more than two standard
  errors), the second opinions under which it turns around: `elo_only`
  (every game played with Elo win chances, no betting lines),
  `steadier_teams` (true strength drawn 50 Elo points around the ratings
  instead of 90), `shakier_teams` (150) or `hot` (each simulated result
  also moves the two teams' strength for the rest of the season,
  K = 20; its lean line says "the answer changes if this result also
  says how good the teams really are"). A second opinion turns a swing
  around when it points the other way by more than its own standard error
  (`bear_down_core::turns_around`). Empty for a firm pick, for a swing
  within noise, and in older files. A pick with any is a lean: the page
  says "Probably the Packers" instead of "Root for the Packers", and `why`
  starts with the line that names what it depends on, such as "A lean, not
  a firm pick: the answer changes if teams are further from their ratings
  than we assume." ([BEAR-017](requirements.md#bear-017-a-pick-that-rests-on-an-assumption-says-so)).
- `tier`: `matters` (at least 0.05 points, with confidence), `small` (too
  close to the line to call), `negligible` (under 0.05 points, with
  confidence) or `none` (the game can't reach the Bears in any season, from
  the schedule alone).
- `why`: the plain-language explanation, never empty. For a pick, the
  rivalry, then each measured channel (biggest first, up to four) with the
  team it favors and its size, then a net line when channels pull opposite
  ways. For "doesn't matter", a line naming the game and how small the
  difference is, then the channels that did show up or, if none did, the
  open links (who is still in the race, who is on the Bears' schedule). For
  `none`, why nothing can change.
- `channels`: the measured channels behind `why`, biggest first, each
  clearly bigger than its noise. Each has `channel` (`division_title`,
  `wild_card`, `seed`, `playoff_path`, `super_bowl_opponent` or, for a
  playoff game, `bracket`: who advances in the NFC, and so who the Bears
  could face, or whether they advance themselves), `cause`
  (for the first three: `record`, `coin flip` or the tiebreaker step whose
  result differed, such as `strength of victory`; null otherwise),
  `favors` (the team whose win it helps), `share` (its size, as a
  probability), `std_error` and `seasons` (the share of simulated seasons
  in that channel and cause).

## The cheapest way to watch

`watch` answers [BEAR-013](requirements.md#bear-013-the-cheapest-way-to-watch-every-game)
for both answers to the page's one question, so nothing is worked out in
the browser ([plan](plans/2026-12-cheapest-way-to-watch.md)). No antenna
is counted. The solver is `bear_down_core::watch::choices`: exact, over
30-day monthly passes that start on a game day and season passes, with ties
to fewer subscriptions, then fewer services, then the services listed
first. The Rust types are in `cli/src/watch.rs`.

- `market`: the team's home TV market from `data/watch/markets.toml`:
  `name`, `description` (plain words for the page), `source`, `checked`.
- `in_market` and `out_of_market`: one plan each, for a fan whose local
  CBS and FOX stations are the team's and for anyone else in the US.
  - `total_cents`: the total in US cents, before tax.
  - `subscriptions`: in date order, each with `offer` (an id in `offers`),
    `start` (the day to subscribe), `cancel_by` (the last day before a
    monthly offer renews, or null for a season offer), `price_cents` and
    `games` (the game ids it is bought for).
  - `games`: every remaining regular-season game in date order, with `id`,
    `gameday`, `gametime`, `away`, `home`, `outlets` (codes from the data
    files such as `CBS`, `PRIME` or `LOCAL`, the local station in the two
    teams' home markets; empty when not yet known) and `watch`: the offer
    id it is watched on, `free`, `unavailable` (nothing this fan can buy
    shows it) or `unknown` (its outlet isn't set yet, as for week 18 until
    the season file lists it). Those three are left out of the total.
    `source` and `checked` say where `data/broadcasts/<season>.toml` found
    its outlets and when; both are null for a game the Sunday afternoon
    rule sets (the page names it as the league's CBS and FOX rule) or that
    isn't set yet, and missing in files written before they were added.
  - `runner_up`: the next cheapest plan whose services aren't all in
    the cheapest one, when it costs at most $10 more, so a fan can pay a
    little for convenience (one live-TV service instead of several
    streamers, say). Same shape, without a `runner_up` of its own, and it
    shows the same games. Missing when there is none, and in files written
    before it was added.
  - `flex`: on the cheapest plan only, what flexes could add (phase 5 of
    the plan): the league moving a Sunday afternoon game to Sunday,
    Monday or Thursday night, and so to NBC, ESPN or Prime Video, or a
    night game out to a Sunday afternoon on CBS or FOX to make room, or
    switching a Sunday afternoon game between CBS and FOX.
    `expected_cents` is the sum over every game and window of the chance
    times what reacting would add to the plan (a move that would save money
    counts as nothing). `games` lists each move over a 5% chance (1 in 20) that
    adds something or that the plan as bought would no longer show, most
    likely first, with `id` (in `games`), `window` (`SNF`, `MNF` or `TNF`,
    `SUN` for a move out to a Sunday afternoon, or `SWAP` for a switch
    between CBS and FOX), `outlet`, `gameday`
    (the day it would be played), `chance` (0 to 1, two places),
    `added_cents` and `lost` (true when the plan as bought wouldn't show
    it; missing in files written before it was added). A window a flex
    has already filled that week (a row of `data/flex/history.csv`) gets
    no moves, in or out. `robust` is the
    plan that covers those moves up front, with `total_cents` and
    `subscriptions` (a game id ending `@TNF`, `@SNF`, `@MNF`, `@SUN` or `@SWAP`
    is that game if it moves), or null unless it costs at most twice `expected_cents`
    more. `seasons` are the seasons the model learned from. `cross` sums
    up the switches between CBS and FOX that would add money or lose a
    game from the plan as bought, at any odds: `games` (how many),
    `chance` (the highest for any one, three places), `worst_cents` (the
    most one switch adds) and `lost`; null when none would, and missing
    in files written before it was added. Missing until
    `data/flex/seasons.toml` marks at least three seasons complete, and in
    files written before it was added.
  - `fewer`: on the cheapest plan only, plans that show fewer of the
    games for less, for fans who'd rather miss some than pay for all
    (Jim, 2026-12-22: "most games for [minimum] cost"). Each is the
    cheapest plan that shows its number of games and costs less than any
    plan showing more; most games first, at most four, never one that
    buys nothing. Each has `total_cents`, `shows` (how many of `games`
    it shows, free ones included), `subscriptions`, `missed` (the ids of
    the games it leaves out) and `flex`: the moves over a 1 in 20 chance
    that would take a game it shows onto a service it doesn't buy, in the
    shape of `flex.games` above, with `lost` true and `added_cents` the
    cheapest pass that shows the moved game (missing without a flex
    model). Missing when there are none, and in files written before it
    was added.
- `offers`: every offer any of the plans (or a robust flex plan) buys,
  from `data/watch/services.toml`,
  with `id`, `name`, `price_cents`, `period` (`month` or `season`),
  `source`, `vendor_page`, `checked` and `note`, so the page can show each
  price's source and date.
- `deals`: the deals from `data/watch/deals.toml` that are open on the
  build day and whose `offers` (ids in `offers`) any of the plans buys all
  of, with `id`, `offers`, `text`, `source`, `vendor_page`, `checked` and
  `ends` (the last day, or null for a standing deal). The page shows each
  beside a plan that buys every one of its offers, never in a total.
  Missing in files written before it was added.

## The week ahead

The menu's Schedule is the week ahead ([decision 0018](decisions/0018-what-a-fan-needs-beyond-the-guide.md)):
every game in `games` in kickoff order, grouped by day, with its time,
where to watch and how much it matters to the
guide's team on the Super Bowl goal. Two optional fields on each game
carry what the swings don't (`cli/src/week_ahead.rs`):

- `spread_line`: nflverse's betting line, the home team's expected
  margin (negative when the away team is favored). The page
  doesn't show it (decision 0028); only the live estimates read it. Missing when nflverse has none.
- `tv`: who shows the game. `outlets` are the national or regional
  outlets as data file codes (never `LOCAL`; empty when not set yet, as
  for week 18 before week 17 and for playoff games until the season file
  lists them); `regional` is true for a Sunday afternoon CBS or FOX game;
  `source` and `checked` come from `data/broadcasts/<season>.toml`, and
  are null when the league's Sunday afternoon rule set the outlet.
  Missing when no broadcast file covers the season.

Both are missing in older files and archived weeks, and the page then
leaves them out.

Once a game of the week has finished, the guide also has `played`: the
week's finished games (Jim, 2026-12-14: "each week should just include
all the games"), each with `id`, `gameday`, `gametime`, `away`, `home`,
`away_score`, `home_score`, `home_win_probability` and `odds_source` as
our model had them before the week's first kickoff, `spread_line`, `tv`,
and a `champion` and `playoffs` verdict (`root_for`, `tier`, `swing`)
from a simulation of the season as it stood just before the week
(`Schedule::as_of`). The page shows each as a collapsed final score with
"Good for the Bears", "Bad for the Bears" or "Barely mattered", opening
onto what we said before it in the past tense. That simulation runs only
while part of the week is played; if it fails, `played` is left out and
the guide still ships. Missing when no game has finished, and in older
files. Where `proven_before` settles a game, the page goes by it: "Good" or
"Bad" for the proven side, "Couldn't affect" or "Could have gone either way",
opening onto what was proven, with no number. `by_rules` is the team the
rules took before the week, from the standings and tiebreakers alone
([decision 0024](decisions/0024-rules-first-then-ratings-then-odds.md)),
missing when they took none: a game with no proof is good or bad by that
side, and only a game with neither goes by the odds. The team's own game is
always judged by whether it won, even once it is out. The section names its sources and build time, and says
so when the guide is more than 26 hours old.

## Example

```json
{
  "generated_at": "2026-11-26T14:47:09Z",
  "season": 2026,
  "week": 12,
  "simulations": 100000,
  "model": "2026-12-05",
  "inputs": "3f9a0c1e7b2d4a68e1c05b9f2d7e4a13",
  "simulator": "9b1e0d4c27a8f3e65d0c1b2a3f4e5d6c",
  "latest_game": { "id": "2026_12_GB_LA", "gameday": "2026-11-25", "away": "GB", "home": "LA", "away_score": 13, "home_score": 26 },
  "team": "CHI",
  "focus": {
    "record": { "wins": 8, "losses": 2, "ties": 0 },
    "odds": { "playoffs": 0.907, "divisional_round": 0.580, "conference_game": 0.301, "super_bowl": 0.145, "champion": 0.068 },
    "division_lead": 1.0,
    "division_rival": "DET"
  },
  "banner": {
    "headline": "Bears win! Chicago 39, Lions 35.",
    "lines": ["Alone in first place in the NFC North, a game ahead of the Lions.", "Six straight wins."],
    "gameday": "2026-11-26"
  },
  "games": [
    {
      "id": "2026_12_CHI_DET", "gameday": "2026-11-26", "gametime": "13:00", "away": "CHI", "home": "DET",
      "home_win_probability": 0.569,
      "odds_source": "line",
      "champion": {
        "if_home_wins": 0.055, "if_away_wins": 0.083, "swing": -0.028, "std_error": 0.001, "root_for": "CHI", "tier": "matters",
        "why": [
          "The Bears' own game: a win over the Lions, a division rival, counts twice in the NFC North race.",
          "NFC North title, on record: a Bears win helps the Bears by 1.6 Super Bowl points."
        ],
        "channels": [
          { "channel": "division_title", "cause": "record", "favors": "CHI", "share": 0.0157, "std_error": 0.0008, "seasons": 0.363 }
        ]
      },
      "playoffs": { "if_home_wins": 0.864, "if_away_wins": 0.963, "swing": -0.099, "std_error": 0.0009, "root_for": "CHI", "tier": "matters", "why": ["..."], "channels": [] }
    }
  ]
}
```

## results.json

The season's regular-season finals, for the page's playoff picture if the
scores hold (phase 4 of the
[real-time plan](plans/2026-12-real-time.md#the-estimate-loop)). `bear_down
standings --results <path>` writes it from the same nflverse games as the
standings page; the types and the counting are in `core/src/picture.rs`.
The page reads it only while a live game is on, so it adds nothing to the
first load. Without games, the build writes none and the page shows no
picture, unless the live Worker has newer finals (below).

| Field | Type | Meaning |
| --- | --- | --- |
| `format` | string | `bear-down-results/1`; the page reads no other. |
| `generated_at` | string | When the build read the results, RFC 3339 UTC. |
| `season` | number | The season; the page uses it only with that season's guide. |
| `games` | array | Every regular-season game with a final score, in schedule order: `id` (the nflverse id the live scores use), `away`, `home`, and `winner`: `home`, `away` or `tie`. |

While a game is on, the page adds every live score it would show (fresh
games on, and finals) that `games` doesn't have yet, each won by the team
ahead (a tie as a tie), and seeds the team's conference with the
standings and tiebreakers of decision 0005, a tie left after strength of
schedule going to the team listed first. A game in both counts once, as
`games` has it.

### Between deploys

The site writes `/standings` and `results.json` only when it deploys, but
the odds follow each final, so without this the site could call a team 12-3
on one page and 11-3 on another. So both take newer finals from Bear Down's
own live Worker ([live/src/standings.rs](../live/src/standings.rs)):

1. When a try of the `Oddsmaker` finds a final in nflverse's games, it asks
   the odds Container for the standings as well (`POST /standings` on
   `bear_down compute serve`,
   [cli/src/compute/standings.rs](../cli/src/compute/standings.rs)):
   `built_at`, `title` and `body`, the HTML of `<main>` from the same code as
   the built page, and `results`, this file. It asks again each morning in
   season, with [the injury reports](injuries-json.md#every-morning), so a
   corrected score or a missed final shows by then.
2. The Worker refuses an answer with anything in it but the standings, and
   keeps the last good one. Only nflverse's finals are in it, never the live
   source's.
3. `/standings` asks for it (`GET /api/standings` on the site's own host,
   [web/public/newer.js](../web/public/newer.js)) and shows it when its
   `built_at` is later than the page's own. The body ends with the week bar
   (BEAR-025), which goes on top; a page for a week still to come keeps its
   own. A played week's page (`/standings/2026-15`) never asks, and one for
   a week that ends between deploys has its last standings at the next. The playoff picture reads `GET
   /api/results` beside `results.json` and uses the later one. With no
   answer, both stay as they were built.

`GET /api/problems`, for the admin, says under `odds_tally.standings` when the kept
ones were read, how many finals they count and how many asks have failed in
a row. `ODDS_SEAT = "off"` turns it off with the Container.

#### Stats and matchups

`/stats`, `/matchups` and each team's page under them
([live/src/pages.rs](../live/src/pages.rs)) refresh the same way, each
section's 33 pages in one answer:

- `POST /stats` and `POST /matchups` on `bear_down compute serve`
  ([cli/src/compute/pages.rs](../cli/src/compute/pages.rs)) answer
  `built_at` and `pages`: `team` (`null` for the section's own page),
  `title` and `body`. There are none before the season's first stats. When
  nflverse can't be read the answer is an error, never a page that says so.
- The `Oddsmaker` asks for both each morning in season, when nflverse has
  added the night's stats, and for the matchups after each final it finds.
  The Worker keeps all of a section's pages or none of them.
- Each page asks for its own, such as `GET /api/stats/CHI`. A played
  week's stats never ask. While a final can still change Matchups, its
  pages carry the standings' "Not updated since" note.

`odds_tally.stats` and `odds_tally.matchups` say when the kept ones were
read and how many asks have failed in a row.

## The archive

The site also serves past weeks' guides for the archive
([plan](plans/2026-11-archive.md)), each in this same format:

- `archive/<season>-week-<nn>.json`, such as `archive/2026-week-07.json`:
  the Bears' guide `bear_down --week <n> --season <year>` writes, so its
  `week` is that week.
- `archive/teams/<team>/<season>-week-<nn>.json`, such as
  `archive/teams/DET/2026-week-07.json`: every other team's guide for that
  week, which `--team <team>` would write.
- `archive/index.json`: the weeks there are, as
  `{"weeks": [{"season": 2026, "week": 7}, ...]}`. Order doesn't matter.
  The page reads it (`ArchiveIndex` in `web/src/data.rs`) and offers the
  weeks in its week bar (BEAR-025), none when the file
  is missing or isn't valid.
- `archive/published.json`: what the site published for each past
  regular-season week the [record](#the-record) holds, so a rebuilt week can
  show "We said then" beside it (BEAR-016). `weeks` holds, oldest first,
  `season`, `week`, `published_at` and `model` of the week's first recorded
  build, `teams` (every team's `playoffs` and `champion` odds in that
  build, as the record scores them) and `games` (`id`, `away`, `home`,
  `home_win_probability`, `odds_source`, and the `published_at` and `model`
  of the last build that showed the game before kickoff). Weeks from before
  the record started and playoff rounds aren't there; without the record
  (a PR's build, or D1 not answering) the file is `{"weeks":[]}`. The page
  reads it in `web/src/said_then.rs` and, for a week it lists, shows the
  team's odds then, naming the model (not each game's chance, decision 0028); any other
  week keeps the "rebuilt with today's model" note alone.

`bear_down --teams-dir <site>/teams --archive <site>/archive` writes them
on every deploy, into the bundled site, simulating each week once for all
32 teams (a game-day deploy adds `--archive-keep` and simulates only the
weeks not there yet):
a file for each team and each regular-season week of the latest season whose games have all
been played, oldest first in the index. The week the live guide shows still
has games left, so it is never there, and playoff rounds are left out.
Every one of those files, kept and copied ones included, gets its `clinch`
worked out again on each deploy from the results before its week
(`cli/src/archive/certain.rs`): about 7 seconds for 15 weeks and 25 to 39 for
a whole season, on 4 cores. Each also gets `proven`, the sides proven from the results before its week
(decision 0027), which Picks shows for that week and Schedule's finals go by.
That is 5 seconds for an early week and up to a minute and a half for weeks
14 to 16, for all 32 teams on 4 cores, so a file whose `proven.version` is
the version in use keeps it: only a new week, or a new version of the picks,
is worked out. Each of their `games` also gets `final_score`,
`{"away": 20, "home": 27}` (`cli/src/archive/scores.rs`), which is only in
the archive's guides.
`bear_down record score --published <site>/archive/published.json`, the
same run that scores the record, writes `published.json` (`cli/src/record/published.rs`).

## The weeks to come

Every week still to come has a guide for each team too (BEAR-025), in this
same format, at the archive's paths under `ahead/`: `ahead/2026-week-17.json`,
`ahead/teams/DET/2026-week-17.json` and `ahead/index.json`. Their `week` is
the week to come, and their results are today's: `focus`, `latest_game`
and the goals in `clinch` are as in the live guide. `games` are that week's,
measured with the games before it that aren't played yet simulated like the
rest, and the `clinch` moves are what holds over every way those can end.
They have no `played`, `banner` or `watch`.

`bear_down ahead --dir <site>/ahead` (`cli/src/ahead.rs`) writes them on
every deploy, about half a minute a week for all 32 teams on 4 cores. The
index is empty from the season's last week on. Between deploys they stay as
they were; the page says a week's picks are from the results so far.

## The threats files

`/threats/<team>.json` holds a team's biggest threats, which the Threats
place reads (BEAR-030, `bear_down_core::threats::File`). It is beside the
guide and not in it, so the guide and the odds stay as they are.

```json
{
  "schema": "bear-down-threats/1",
  "team": "CHI",
  "built_at": "2026-12-30T05:00:00Z",
  "state": "open",
  "season": 2026,
  "week": 17,
  "basis": "An estimate, not a proof: ...",
  "plays": "DET",
  "rows": [
    {
      "rival": "SF",
      "one_seed": 0.021,
      "division": 0.0,
      "wild_card": 0.009,
      "game": { "id": "2026_17_SF_SEA", "away": "SF", "home": "SEA", "part": 0.012 }
    }
  ]
}
```

A row is a rival of the team's conference, the biggest total first, and
its three numbers are chances between 0 and 1 of the title: what the
rival's wins from here on cost the team at the 1 seed, the division and a
wild card (`bear_down_clinch::swing::rows`). A number below zero means the
rival's wins help. `game` is the rival's game of the week with how much of
the row it is, and is left out when the rival doesn't play or plays the
team. `plays` is the rival of its conference the team plays this week.
`basis` is `swing::BASIS`, the words the page shows above the first
number. `state` is `open` with those fields, or one of three without
them: `early` with `opens_after_week`, when more than six weeks of the
regular season are left; `over` after the regular season; `unavailable`
when the rows couldn't be worked out.

`bear_down threats --site <site>` (`cli/src/threats.rs`) writes all 32 on
every deploy, before `bear_down page`: about 3 minutes on four cores
before week 13 and half a minute before week 17. Between deploys they
stay as they were.

## Running the CLI

From `bear_down/`:

```sh
cargo run --release -p bear_down_cli -- --out web/public/rooting.json --teams-dir web/public/teams
```

`--team <abbr>` writes another team's guide to `--out` instead of the
Bears', and `--teams-dir <dir>` writes every team but that one to
`<dir>/<team>.json`, on as many threads as the machine has cores.

`bear_down page --guide web/public/rooting.json --index web/index.html
--site web/public` then writes that guide into `index.html` in the app's
own markup (between its `prerender` markers, `cli/src/prerender.rs`), so
the page is readable before the app runs or with JavaScript off
(WEB-201), writes a page for each of the app's other places with that
place prerendered the same way (`schedule.html`, `watch.html` and
`how-it-works.html`, served at `/schedule`, `/watch` and `/how-it-works`,
`cli/src/places/`; `--record <record.json>` adds the published record to
How it works and `llms.txt`), and writes `robots.txt`, `sitemap.xml`,
`llms.txt` and the money page (`money.html`, served at `/money`, with `pages.css`) beside
it. The release runs `page` once more on the bundled `index.html` to sort
the stylesheet links `dx bundle` adds into cascade order, so the guide is
styled at first paint. The app keeps the prerendered guide until its own
has loaded (How it works: until the record has), then swaps it in one
frame with nothing moving. The committed `index.html` holds the committed
sample's; run the command again when the sample changes (a test checks).
The places' prerendered markup for the same sample is in
`web/tests/fixtures/prerender/`, which the browser tests serve; run
`BEAR_DOWN_BLESS=1 cargo test -p bear_down_cli places` when it changes.

The simulation downloads nflverse `games.csv` (decision 0006) unless `--games` gives a
local path or another URL, and runs 100,000 simulations unless
`--simulations` says otherwise. Games close to the 0.05-point line get up to
four times as many. A weekly build takes under a minute in a release build
for one team, and about four minutes for all 32 on four cores.

A download that fails for a moment (a 5xx or 429 answer, or a broken
connection) is tried three more times, after 1, 2 and 4 seconds
(`cli/src/download.rs`). A 404 or a timeout fails at once.

### The odds Container

`bear_down compute serve` is the odds Container's program (decision 0019
point 7, [plan](plans/2026-12-odds-compute-on-final.md)). It listens on
port 8080 and answers `POST /compute` with `{"current": <D1's current
inputs key or null>, "pending": [<nflverse game ids>]}`: it downloads
`games.csv`, says which pending games it now `scored` and which are still
`waiting`, and returns the inputs `key` with all 32 `guides` (each in the
shape of `teams/<team>.json`), or `guides: null` when the key is the
current one. The guides are the ones the release step builds for the same
code and `games.csv`.

A request may also name `live` (`[{"id", "away_score", "home_score"}]`,
finals both live sources agree on) and `known` (the provisional key last
written). A pending game `games.csv` still lacks is then simulated with
its live score: the answer lists it in `provisional`, its `key` is a
provisional key that is never the one nflverse's own `games.csv` makes
(`inputs::provisional_key`), and every guide carries both, so the
`Oddsmaker` writes them as provisional rows that never become current
(fast-guide-refresh step 4, [decision 0019](decisions/0019-odds-computed-on-events-served-by-the-api.md)
point 5). `--games` and `--simulations` work as above, for local runs; the
Container uses the defaults. The module docs in
`cli/src/compute/` describe the requests it refuses.

Its one caller is the live Worker's `Oddsmaker` Durable Object
(`live/src/oddsmaker.rs`), which starts it on a final, checks its answer
(32 guides of distinct teams under one key, each under 100 KB) and writes
the rows and the new current key to D1 as one batch. The Container runs
on Cloudflare's Durable Object scheduling: `live/wrangler.toml` names its
one image `odds`, and the `Oddsmaker` starts it from that image on a
`standard-4` instance (`IMAGE` and `INSTANCE` in `live/src/oddsmaker.rs`).

The image is `cli/Dockerfile` (rules in
[standards/docs/containers.md](../../standards/docs/containers.md)), built
from the repository root:

```sh
docker buildx build --platform linux/amd64 -f bear_down/cli/Dockerfile -t bear_down_compute .
docker run --read-only -p 8080:8080 bear_down_compute
curl -X POST localhost:8080/compute -d '{"current":null,"pending":[]}'
```

It is a static musl binary on distroless `static`, about 3.7 MB
compressed. musl's own allocator held the simulator's threads on one lock
(2,000 seasons took 32 seconds instead of 1), so that build uses mimalloc;
a full 100,000-season week took 41 seconds on four cores against 35 for
the glibc build, with the same numbers.

Its HTTPS, like every `bear_down` download, is `rustls` on `aws-lc-rs`
with the hybrid post-quantum key exchange `X25519MLKEM768` offered first,
and trusts the roots in the base's `/etc/ssl/certs` rather than a bundled
list (security rule 6, IMG-004; `cli/src/tls.rs`). `aws-lc-rs` builds in
the Alpine stage with no extra packages.

## The record

What the site published, kept so it can be checked
([BEAR-016](requirements.md#bear-016-the-odds-are-calibrated-and-the-record-is-shown);
the [prediction model plan](plans/2026-12-prediction-model.md), finding 5).
The entry code is in `core/src/record.rs`, the recorder in
`live/src/record.rs`, the scoring in `cli/src/record/`
([decision 0016](decisions/0016-track-record-in-bear-downs-own-database.md)).

- **The `bear_down_record` table** in Bear Down's own D1 database
  (`jimhillr-bear-down`) holds one row per build of the live site,
  appended and never changed: triggers refuse any update or delete. The
  live Worker's `Recorder` Durable Object looks at the site every 15
  minutes; when `/rooting.json` names a build it hasn't kept, it reads all
  32 guides (all from one build, or nothing is kept and it tries again)
  and `/version.json`, and adds the row. A build whose inputs key is
  already in the table adds no row: it published the same odds, only
  later ([decision 0019](decisions/0019-odds-computed-on-events-served-by-the-api.md)
  point 3). Nothing is kept once the season is over.
- **Nothing serves the rows over HTTP.** The site's deploy reads them,
  oldest first, with `wrangler d1 execute jimhillr-bear-down --remote
  --json` and its own Cloudflare token. Each row's `entry` has `published_at` (the guides'
  `generated_at`), `commit` (from `/version.json`), `model`, `season`,
  `week`, `round`, `inputs` (the guides' inputs key), `simulator`,
  `simulations`, `teams` (each team's `playoffs` and `champion` odds)
  and `games` (`id`, `away`, `home`, `home_win_probability`,
  `odds_source`). The row's `inputs` column holds the key too
  (`live/migrations/0003`). Rows kept before the record kept the key have
  none of `inputs`, `simulator` or `simulations`.
- **`record.json`** on the site is that record scored by
  `bear_down record score --entries <path> --out
  web/public/record.json`, which the site's deploy runs on that answer
  (`--entries` also takes plain JSON Lines, one entry a line): `generated_at`,
  `model` (this build's), `started` (the first recorded build, or null),
  `latest` (the newest recorded build, or null), `health` (below),
  `builds`, `models` (every version in the record, oldest first),
  `moves` (every build, oldest first: `published_at`, `model`, `inputs`
  and `moved_by`, what moved its odds from the build before: `first`,
  `model`, `simulator`, `simulations`, `schedule` for a new final, a
  corrected score, a moved line or a moved game, `nothing` for a repeat
  of the same key, or `unknown` when a build names no key), `by_model`
  (each version's `model`, `builds` and `games`, scored like `games`
  below, so the page can show each version's own record),
  `by_source` (the games scored again by where each game's last published
  chance came from: `source` is `line`, `elo`, or `unknown` for guides
  older than `odds_source`, each with `games`, only for sources the
  record has, since the backtest scores line and Elo chances very
  differently),
  `error` (only when the record couldn't be read: why, with nothing
  scored, so the page says so rather than show an empty record), and
  `games`, `playoffs` and `champion`, each with `scored`, `pending`,
  `brier`, `base_rate_brier` (always saying how often it happened) and
  `bins` (`low`, `high`, `count`, `said`, `happened`). A game is scored on
  the last chance published before it was played, from the favorite's
  side; season odds on each week's first build, playoff odds for
  regular-season weeks once the field is set, Super Bowl odds once it is
  played. `backtest` holds the same scores for 2005 to 2025 from
  [model-scorecard.json](model-scorecard.json), which `bear_down backtest`
  writes beside [model-scorecard.md](model-scorecard.md).
- **`health`** says whether the recorder keeps up with the site.
  `bear_down record score --live <rooting.json path or URL>` reads the
  guide the site shows before this deploy, and the deploy passes it its
  own address. `ok` comes first, so the `cd` eval `live-record-keeps-up`
  looks for `"health":{"ok":true`. `live` is that guide's `generated_at`
  (or null), and `recording` says what was found: `kept` (the live build
  is in the record, by its time or its inputs key), `waiting` (not yet,
  but it has been up under an hour, the recorder's four looks, or the
  newest kept build is within 30 hours of it), `behind` (in season, none
  of those: the recorder stopped keeping builds), `unread` (the deploy
  couldn't read the record from D1), `off_season` (the live guide has no
  week, so nothing is kept) or `unknown` (no live guide, or it couldn't
  be read; the site's own evals catch that). `ok` is false only for
  `behind` and `unread`, and the deploy log then has a warning.
