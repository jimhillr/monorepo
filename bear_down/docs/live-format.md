# `bear-down-live/1`

The file Bear Down's live Worker ([bear_down/live](../live/README.md))
serves at `GET /v1/live/scoreboard.json`, sends over
`GET /v1/live/socket` after every poll and puts in the `scores` of
`POST /v1/live/first` (all to a site pass only), and the
only shape the page reads for live scores ([decision 0015](decisions/0015-live-data-apart-from-the-simulation.md)).
Every source's reply is turned into it, so the page never sees a vendor's
format. The Rust types are in
[live/src/format.rs](../live/src/format.rs); an example is
[live/fixtures/sunday-in-progress.json](../live/fixtures/sunday-in-progress.json).

All times are RFC 3339 in UTC (`2026-12-13T19:42:10Z`).

## The file

| Field | What it is |
| --- | --- |
| `format` | Always `"bear-down-live/1"`. A change the page can't read gets a new number. |
| `state` | `live` (a game is on and the scores are current), `idle` (nothing on), `stale` (the last fetch failed, or the file is over 2 minutes old while games are on; the page still goes by `fetched_at`, so one failed fetch hides nothing), `paused` (the day's 300,000 requests are spent, or this client's 6,000; no games until midnight UTC) or `no_source` (no live source is switched on). |
| `source` | The seat the scores came from, named on the page. |
| `fetched_at` | When the scores were last fetched successfully; empty if never. |
| `next_poll_seconds` | When the page should ask again: 15 while a game is on, 60 once most of the day's budget is spent, until midnight UTC when paused, and up to an hour when nothing is on. |
| `push` | Left out unless a game is on and the Worker's `LIVE_PUSH` switch allows it: `on` (the page should open the socket and stop asking) or `try` (only a page opened with `?push=on` should). The first file without it on a socket is the last one: nothing is on, and the page asks again after `next_poll_seconds`. |
| `games` | The games the source knows this week, below. |

## A game

| Field | What it is |
| --- | --- |
| `id` | The nflverse `game_id` (`2026_15_DET_MIN`), so the page joins it to the guide. |
| `state` | `scheduled`, `in_progress`, `halftime`, `final` (only when the source says so) or `off` (postponed, suspended or cancelled). |
| `kickoff` | Kickoff time. |
| `away`, `home` | nflverse team abbreviations. |
| `away_score`, `home_score` | Points. |
| `period` | 1 to 4, 5 and up for overtime, 0 before kickoff. |
| `clock` | Time left in the period as of `fetched_at` (`"4:12"`), empty between quarters, at the half and when the source gives none (overtime, so far). |
| `possession` | Team with the ball, empty when unknown. |
| `changed_at` | When the source last changed this game. |
| `final_check` | For a final: `confirmed` (the second source agrees; the odds may then use the score before nflverse has it, as provisional odds for our own page only, live/README.md), `disputed` (it doesn't: the page says "Final, being checked" and the simulation waits) or `unchecked`. |

## When a game starts

`in_progress` follows the source, not the kickoff time. On Friday 2026-12-25
BALLDONTLIE first showed its three games as on 111, 248 and 729 seconds after
the scheduled kickoff (about 2, 4 and 12 minutes; `starts` in the Worker's
`/infoz`), read every 15 seconds. That includes however late the real kickoff
was. Until then the game is still `scheduled`.

## What the page does with it

Freshness rules from the plan's
["Trust"](plans/2026-12-real-time.md#trust-every-number-says-what-it-is-and-how-old-it-is)
section: show the age and source, say **Delayed** past 30 seconds, take
live scores down past 2 minutes, and fall back to the kickoff clock for
`paused` and `no_source`. `stale` changes none of that: the scores' age
decides. The page work is
[`web/src/live.rs`](../web/src/live.rs) (BEAR-015).
