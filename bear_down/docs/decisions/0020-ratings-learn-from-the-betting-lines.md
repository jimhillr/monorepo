# 0020. Ratings learn from this week's and next week's betting lines

- Status: Proposed
- Date: 2026-12-14
- Adds to: [0004](0004-elo-win-probabilities.md) (win chances) and
  [0017](0017-second-opinions-on-each-pick.md) (the `elo_only` second
  opinion)
- Plan: [2026-12-prediction-model.md](../plans/2026-12-prediction-model.md),
  finding 3 and step 6
- Tuning: [elo-tuning.md](../elo-tuning.md#learning-from-the-betting-lines)

## Context

Every game this week and next is played with its betting line, which is
the best single-game forecast we have (Brier 0.210 against Elo's 0.220).
Every game after that is played with Elo, which is built only from
results. So when the line knows something Elo doesn't (a starting
quarterback out for the season, a trade, a team that is better than its
record), the simulator believes it for two weeks and then snaps back to
the old rating for the rest of the season and the playoffs. Those later
games are most of what moves playoff and Super Bowl odds early in a
season.

## Decision

- Before each build, each team's rating moves **three quarters** of the
  way toward what its betting lines for the current week and the next
  say (`EloParams::market_weight` = 0.75, `bear_down_core::market`):
  - a line becomes an Elo edge with the same win chance
    (`Φ(spread / 11.5)`, read as at most 99%);
  - each game's gap between that edge and Elo's edge is split evenly
    between the two teams, and a team with two lined games takes the
    mean of its two shares;
  - the shift lasts for the rest of the simulated season and the
    playoffs, with no fading. A fading shift was tried and scored worse
    (below).
- The shift sits on top of Elo and is rebuilt from the latest lines on
  every build. Results update Elo alone, so a shift never compounds and a
  line that moves back takes its shift with it.
- Games with a line still play by the line; nothing changes for this
  week's and next week's games themselves.
- The `elo_only` second opinion (decision 0017) drops the shift too: it
  asks what the pick looks like if the market is wrong, so it uses
  ratings from results alone.
- `MODEL_VERSION` becomes `2026-12-14`, so the published record and the
  inputs key (decision 0019) see the change.

## Evidence

Tuned on 2005 to 2014 and checked on 2015 to 2025, using only the lines
that were posted at the time (`Schedule::as_of` keeps this week's and next
week's):

| Weight (fading per week) | Games 2+ weeks out, Brier 2005 to 2014 | Brier 2015 to 2025 | Slope 2015 to 2025 |
| --- | --- | --- | --- |
| 0 (Elo alone, before) | 0.22582 | 0.23011 | 0.92 |
| 0.5 | 0.22328 | 0.22746 | 0.95 |
| 0.5 (fading 0.8 a week) | 0.22446 | 0.22869 | 0.95 |
| **0.75** | 0.22276 | 0.22692 | 0.92 |
| 1 | 0.22270 | 0.22685 | 0.88 |

Season odds from the simulator (1,000 seasons a week):

| Weight | Playoff Brier 2005 to 2014 | Playoff Brier 2015 to 2025 | Slope | Super Bowl Brier 2015 to 2025 | Slope |
| --- | --- | --- | --- | --- | --- |
| 0 | 0.1250 | 0.1286 | 0.92 | 0.0282 | 1.17 |
| 0.5 | 0.1232 | 0.1271 | 0.93 | 0.0281 | 1.19 |
| **0.75** | 0.1227 | 0.1268 | 0.92 | 0.0280 | 1.18 |
| 1 | 0.1226 | 0.1267 | 0.91 | 0.0281 | 1.13 |

0.75 and 1 tie on the older seasons; 0.75 is better calibrated on single
games and on Super Bowl odds in the older seasons (slope 0.81 against
0.78), so it is the default. The spread of team strength (90 Elo points,
decision 0013) was tried at 75 and 105 with the shift and stays at 90.

On the full scorecard (every week of 2005 to 2025, 4,000 seasons a week),
playoff odds go from Brier 0.1268 to 0.1248 (slope 0.94 both), and in
weeks 1 to 4 from 0.1904 to 0.1865. Super Bowl odds stay at 0.028 (slope
1.04 to 1.00). Elo alone and with the shift are side by side under
"Ratings, weeks ahead" in [model-scorecard.md](../model-scorecard.md).

## Consequences

- Fans see odds that follow the market's view of a team for the whole
  season, not only for two weeks. The page's "What the model uses" says
  so.
- The odds now move when a line moves, even with no new final. They
  always did for this week's and next week's games; now every later game
  moves too. Decision 0019's inputs key must include the lines
  ([odds-inputs-key](../../issues/odds-inputs-key.md)).
- `bear_down_core::backtest::weeks_ahead` and the season odds backtest
  apply the shift, with `market_weight` 0 for Elo alone. Tests fail if
  the shift stops beating Elo alone two or more weeks out on 2015 to
  2025, or the season odds get worse.
- No new data: the lines are already in nflverse's `games.csv`
  (CC-BY, decision 0006). No build time to speak of: one pass over at
  most 32 games.

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (32 team guides a night, plus game-day rebuilds) | $0 | None new: the shift is computed once per build in microseconds | Done in this PR |
| 5x (five guides of this shape) | $0 | None new | A session per sport to tune its weight, where it has betting lines |
| 100x | $0 | None new | None beyond tuning |

## Downsides

- **The market can be wrong for a long time.** A line priced on a rumor
  now moves the whole season. The shift is rebuilt every build, so it
  lasts only as long as the line does.
- **More leans.** `elo_only` now differs from the main model in every
  later game, not only this week's and next, so a few more picks may
  show as "Probably".
- **Tuned on 21 seasons.** The weight was picked on one block and checked
  on the next, and kept round; the tests keep it from sliding.
