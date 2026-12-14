# 0004. Elo ratings for single-game win probabilities

- Status: Accepted
- Date: 2026-11-25

## Context

The simulator needs a probability for every remaining game. Options were Elo
ratings computed from results, betting point spreads, or a mix. Spreads are
only reliable for the coming week and good sources usually need a paid API.

## Decision

- Use Elo only for v1, computed from nflverse results
  ([0006](0006-nflverse-data.md)).
- Ratings are rebuilt from historical seasons on every build, so the build
  needs nothing stored from earlier runs.
- Between seasons, each rating moves one third of the way back to the
  average (1505).
- Starting parameters, to be tuned against past seasons: K = 20, home-field
  advantage of about 48 Elo points (none at neutral sites), and a
  margin-of-victory multiplier.
- Win probability is `1 / (1 + 10^(-diff / 400))`, where `diff` includes
  home-field advantage.

## Consequences

- No API keys and no paid data.
- Elo ignores injuries and quarterback changes, so it is weaker than the
  betting market for the current week.
- Amended 2026-11-26 (Jim: "we are leaning too heavily on Elo"): every
  remaining game with a betting line in `games.csv` (nflverse publishes
  them about two weeks ahead) uses the line instead, as
  `Φ(spread_line / 13.45)`. Elo covers later games and the playoffs.
- Amended 2026-11-27: tuned by Brier score on 2005 to 2025 games
  ([elo-tuning.md](../elo-tuning.md)). Home field is now 30 Elo points,
  since the home edge has shrunk since 2019; K = 20, the one-third
  regression and the margin multiplier held up and stay.
- Amended 2026-12-05 by [0013](0013-uncertain-team-strength.md): a
  simulated season plays its Elo games with each team's rating plus a
  draw 100 points wide (`rating_sd`). The chance shown for a game is
  unchanged.
- Amended 2026-12-05: the line is read as `Φ(spread_line / 11.5)`. The
  old divisor called favorites 77% that won 82%; 11.5 was picked on 2005
  to 2014 and is calibrated on 2015 to 2025. The moneyline was scored and
  was no better ([elo-tuning.md](../elo-tuning.md#against-betting-lines)).
- Amended 2026-12-13: retuned for the games Elo plays now, two or more
  weeks out and the playoffs ([elo-tuning.md](../elo-tuning.md#tuned-for-games-two-or-more-weeks-out)).
  Between seasons each rating now moves halfway back to the average, not
  one third: on 2015 to 2025, games two or more weeks out score 0.2301
  against 0.2315, with a slope of 0.92 against 0.77. K = 20 and home
  field 30 stay.
