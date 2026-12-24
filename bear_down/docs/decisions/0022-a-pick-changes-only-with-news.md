# 0022. A pick changes only with news

- Status: Proposed
- Date: 2026-12-24
- Adds to: [0003](0003-own-monte-carlo-simulator.md) (the simulator and its
  shared random draws) and [0017](0017-second-opinions-on-each-pick.md)
  (when a pick is firm)
- Related: [0019](0019-odds-computed-on-events-served-by-the-api.md) (when
  the odds are computed), [0020](0020-ratings-learn-from-the-betting-lines.md)
  (what the betting lines move)

## Context

On 2026-12-24 the Lions' pick in Packers at Bears was "Root for the
Packers" at 11:27 UTC, "Too close to call" at 15:18 and a pick again at
16:12, with no game played in between. The swing is real but small: about
0.075 points of Super Bowl odds.

Rebuilding from nflverse's own history of `games.csv` showed three
separate causes.

1. **That flip was a broken file.** nflverse's 15:05 UTC update had no
   betting line for 15 of the week's 16 games. The build fell back to Elo
   for all 15, and 21 of the 512 Super Bowl verdicts (32 teams, 16 games)
   changed, then all 21 changed back with the 15:15 update. From
   2026-12-07 to 2026-12-24, 8 of the file's 1,493 versions had lost
   every line, or every line but one, for a week with games still to play.
   Each time the next version, 10 minutes later, had them back.
2. **A final re-rolled every other game.** The simulator took its random
   draws in turn, so once a game was final every later game in the season
   got the draw of the one after it. Small swings moved although nothing
   about them had changed.
3. **Close calls were settled too early.** A game stopped getting seasons
   at 400,000, or as soon as it was two standard errors clear, so a pick
   that had just made it was the next build's coin flip.

## Decision

1. **No new odds from a file that lost its lines.** When more than half of
   the week's regular-season games still to play have no line
   (`lines_lost` in `cli/src/schedule.rs`), the current odds stay.
   `bear_down stale --current` says there is nothing to rebuild, so the
   release step reuses D1's guides, and the odds Container answers that
   its key is unchanged and every pending final still waits, so the
   `Oddsmaker` tries again on its usual schedule. With no current odds at
   all the build goes ahead on Elo.
2. **Every draw belongs to its game.** A regular-season game's draw comes
   from the season's seed and the two teams, a playoff game's from its
   place in the bracket, and coin flips have a stream of their own. A
   final or a moved line now changes only what it touches. A test holds
   the simulator to it: with the ratings unchanged, the odds after a final
   are exactly the odds the build before it gave for that result.
3. **More seasons, only for close calls.** A game gets another 100,000
   pairs of seasons until its Super Bowl swing is three standard errors
   clear of zero, or three clear below the 0.05-point line, up to
   1,000,000 (it was 400,000). What counts as a pick doesn't change
   (BEAR-005): two standard errors and not confidently under the line.
4. **Each season is played once, not twice per game.** The season as drawn
   is one half of every game's pair, so only the other half is played, and
   not even that when the game leaves the seeds as they were. The numbers
   are the same to the last digit, and it pays for point 3.

`MODEL_VERSION` becomes `2026-12-28`. The backtest's calibration is
unchanged: playoffs Brier score 0.1248 before and after, Super Bowl 0.0284
([scorecard](../model-scorecard.md)).

## What it does to real updates

Verdicts that changed (a pick, "too close to call" or "doesn't matter")
between consecutive builds, all 32 teams, both sets from nflverse's history
of weeks 15 and 16 of 2026. "Quiet days" are five steps of about a day with
no final; "finals" are six steps with one or more.

| Simulator | Quiet days, Super Bowl | Finals, Super Bowl | CPU for the quiet set |
| --- | --- | --- | --- |
| Before | 69 | 147 | Not measured on its own |
| Point 2 | 55 | 114 | 263 s |
| **Points 2 and 3** | **36** | **108** | **514 s** |
| Point 2, 400,000 seasons for every game | 60 | Not run | 323 s |
| Point 2, 1,000,000 seasons for every game | 32 | Not run | 908 s |

No pick changed sides on any seed of this week's file: every flip is
between a pick and no pick.
Most flips left on a final are news: teams are eliminated and their picks
go. On quiet days a million seasons for every game still leaves 32, because
many real swings sit close to the 0.05-point line, and a moved betting line
carries some of them across it.

## Options

| Option | What it does | Money a month (Now / 5x / 100x) | Why or why not |
| --- | --- | --- | --- |
| **Points 1 to 4 (chosen)** | Removes the broken-file flips and about half of the rest | $0 / $0 / $0 | Less compute than before |
| 1,000,000 seasons for every game | 32 flips instead of 36 on quiet days | $0 / $0 / $0 | 1.8 times the compute for 4 fewer |
| Keep the last pick unless the new evidence clearly goes the other way | Would remove most of what is left | $0 / $0 / $0 | The same inputs would no longer give the same picks (decision 0019 point 1), and the Container would need the last guides. Worth it only if fans still notice flips |
| Fill lost lines from the last good file | Odds stay fresh through a broken file | $0 / $0 / $0 | Needs the old file kept somewhere; every loss so far lasted one update |

## Cost at scale

Measured on 4 cores for all 32 guides: a day with no finals this week took
180 CPU seconds before and 155 now (56 and 41 seconds of wall time). The
heaviest build, once some of the week's games are final and the week is
simulated a second time, took 277 before and 203 now (85 and 53 seconds).
At about 30 computations and 120 empty tries in a game-heavy month that is
about 108 vCPU-minutes and 13 GiB-hours, of the 375 and 25 Workers Paid
includes. The plan's estimate of 56 vCPU-minutes was too low before this
change too: at 277 seconds each it would have been about 145.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1,000 MAU) | $0 more | Container memory: about 13 of 25 GiB-hours included | Done |
| 5x (5,000 MAU) | $0 more: compute follows games, not fans | The same | None |
| 100x (100,000 MAU) | $0 more, for the same reason | The same | None |

## Downsides

- **A long loss of lines freezes the odds.** If nflverse stops publishing
  lines, finals wait too, and the `Oddsmaker` drops one after 6 hours. The
  page keeps saying when it was last updated (BEAR-008). A new week whose
  lines aren't posted yet would look the same; in the two rollovers in the
  history above at least 14 of the new week's 16 games had theirs.
- **A deploy during a loss keeps the old odds** even when it carries a new
  model, until the next build after the lines are back.
- **Up to half the lines can go missing unnoticed.** One or two are often
  missing early in a week, so the check asks for more than half.
- **Real small swings still cross the line** when a betting line moves.
