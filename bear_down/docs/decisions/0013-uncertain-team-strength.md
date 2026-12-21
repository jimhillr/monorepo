# 0013. Team strength is uncertain inside a simulated season

- Status: Accepted, by Jim's approval of the pull request that adds it
- Date: 2026-12-05
- Changes: [0003](0003-own-monte-carlo-simulator.md) ("Elo ratings are not
  updated inside a simulated season") and adds a setting to
  [0004](0004-elo-win-probabilities.md)
- Plan: [2026-12-prediction-model.md](../plans/2026-12-prediction-model.md),
  finding 1

## Context

The simulator played every simulated season with today's Elo ratings as
if they were exact: a team rated 60 points above average was exactly that
good in all 17 games, in all 100,000 seasons. Ratings are estimates, and
teams change during a season. Because a team's error is the same in all
its games, it doesn't average out, so simulated seasons spread too little
and the odds came out too sure. Backtested on every week of 2005 to 2025
([model-scorecard.md](../model-scorecard.md)), teams given an 85% chance
of the playoffs made them 77% of the time and teams given 7% made them
16% of the time (calibration slope 0.73, where 1 is right).

Two ways to fix it were tried on the same backtest:

| Simulator | Playoff Brier score | Slope | Super Bowl slope |
| --- | --- | --- | --- |
| Ratings fixed (before) | 0.1305 | 0.73 | 0.77 |
| "Hot": Elo updates after each simulated game, K = 35 | 0.1275 | 0.91 | 0.92 |
| Each season draws every team's true strength, 100 points wide | 0.1279 | 0.91 | 1.02 |

They score the same. They differ in what a forced game means. With hot
ratings, forcing "the Bears win" also raises the Bears' rating for the
rest of that season, so the two seasons of a pair differ in later games
too, each game's swing mixes "what this result changes" with "what this
result tells us", and the channels of
[BEAR-004](../requirements.md) no longer add up from one game alone.

## Decision

- Every simulated season first draws each team's true strength: its Elo
  rating plus a normal draw with a standard deviation of **100 Elo
  points** (`EloParams::rating_sd`). Games without a betting line, and
  every simulated playoff game, are played with that season's strengths.
- Games with a betting line keep the line's chance, as before
  (BEAR-007). The win chance shown for a game is unchanged: it is the
  line, or Elo with the ratings as they are.
- The draws come from their own random stream of the season's seed, never
  from a game's result. So the two seasons of a pair share the same
  strengths and still differ only in the forced game: swings stay causal
  ("what changes if this game goes the other way"), the channels still
  add up, and a win is not counted as evidence about the team.
- Ratings still don't update inside a simulated season. That line of 0003
  stands; what changes is that the ratings are no longer treated as
  exact.
- 100 was tuned on 2005 to 2014 (80, 100 and 120 tried; 100 and 120 tied)
  and checked on 2015 to 2025, where it took the playoff Brier score from
  0.1334 to 0.1302 and the slope from 0.72 to 0.90. The lower of the two
  tied values was kept because Super Bowl odds start to overshoot above it
  (slope 1.15 on the later seasons at 100, 1.24 at 120).

## Consequences

- Published odds move: long shots up, near locks down. In week 12 of
  2025 the Bears' picks were the same before and after; swing sizes
  changed (their own game from 22.6 to 20.1 playoff points).
- Past weeks are rebuilt with today's model, so they move too.
- A weekly build takes about 6% longer (a win chance is computed per
  simulated game instead of once).
- The guard test `season_odds_do_not_get_worse` now holds the playoff
  slope between 0.85 and 1.15.
- Not fixed here: late-season Super Bowl odds are still too sure (slope
  about 0.8 in weeks 13 to 18); a bye rest bonus (2026-12-14) did not fix
  it, and on 2026-12-21 it proved mostly noise, with no extra playoff
  spread winning on both halves
  ([elo-tuning.md](../elo-tuning.md#late-season-super-bowl-odds)), and one number for all weeks is blunt (early weeks want a
  little more, late weeks less), which
  the 2026-12-13 retune (amendment below) improved: weeks 1 to 4 went
  from slope 0.87 to 0.99.

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (32 team guides a night) | $0 | GitHub Actions minutes: about 6% more simulation time in the nightly build | Done in this PR |
| 5x (five guides of this shape) | $0 | The same 6% on each | A session per sport to tune its number with the backtest |
| 100x | $0 while builds fit free minutes | Nightly simulation minutes, as the archive plan notes | None beyond tuning |

## Downsides

- **One more tuned number.** It was fitted on 21 seasons whose results
  move together. The backtest's guard test and scorecard keep it honest;
  retune it when a season is added.
- **It doesn't learn within a simulated season.** A team that starts a
  simulated season 5-0 is not treated as better than its drawn strength.
  The draw already makes strong and weak versions of each team, which is
  why the scores match the hot simulator's.

## Amendments

- 2026-12-13: with the season regression at one half
  ([0004](0004-elo-win-probabilities.md)), the spread was tuned again the
  same way and is now **90 Elo points**: it ties 80 to 110 on Brier on
  2005 to 2014 with the best log loss, and on 2015 to 2025 scores 0.1285
  with a slope of 0.92, against 0.1301 and 0.88 before
  ([elo-tuning.md](../elo-tuning.md#how-unsure-the-ratings-are)).
