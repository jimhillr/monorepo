# Elo tuning

How the Elo parameters in `bear_down_core::EloParams` were tuned against
past seasons ([decision 0004](decisions/0004-elo-win-probabilities.md)).
Done 2026-11-27 on `core/fixtures/seasons.csv` (every 2002 to 2025 game).

## Method

`bear_down_core::elo::brier_score` replays every played game oldest first
and scores the home team's win probability just before each game in the
chosen seasons: the mean of `(p - result)^2`, with a tie counted as 0.5.
Lower is better, and always guessing 0.5 scores 0.25. 2002 to 2004 only
warm the ratings up.

Each grid was tuned on one block of seasons and checked on the next, so a
value that only fits the past doesn't win:

| Tuned on | Best there (K, home field, regression) | Checked on | Tuned | Starting values |
| --- | --- | --- | --- | --- |
| 2005 to 2014 | 22, 55, 0.5 | 2015 to 2018 | 0.21975 | 0.22014 |
| 2010 to 2018 | 20, 55, 0.5 | 2019 to 2021 | 0.22479 | 0.22254 |
| 2014 to 2021 | 18, 35, 1/3 | 2022 to 2025 | 0.22168 | 0.22178 |

Tuning K and the season regression on old seasons made the next block
worse or barely better, so they stayed at K = 20 and one third. The one
change that held up then is home field. Since then the season regression
was retuned for the games Elo actually plays ([below](#tuned-for-games-two-or-more-weeks-out)):
it is now one half.

## Home field

The home edge has shrunk. Before 2019 about 50 Elo points scores best;
since 2019, 20 to 35 does (2020, with almost no fans, did best at zero).

| Home field | 2005 to 2018 | 2019 to 2025 | 2022 to 2025 |
| --- | --- | --- | --- |
| 20 | 0.22009 | 0.22100 | 0.22184 |
| 25 | 0.21949 | 0.22098 | 0.22162 |
| 30 | 0.21898 | 0.22106 | 0.22149 |
| 35 | 0.21856 | 0.22124 | 0.22145 |
| 48 (starting value) | 0.21791 | 0.22210 | 0.22178 |

The default is now **30**, between the best values for 2019 to 2025 and
2022 to 2025. It scores 0.2211 on 2019 to 2025, against 0.2221 with 48.

## Margin multiplier

Turning the margin multiplier off (`EloParams::margin = false`) scores
0.2266 on 2019 to 2025, much worse, so it stays on.

## Against betting lines

The betting lines in the same file score about 0.210 on 2019 to 2025, well
ahead of any Elo setting. That is why every game with a line uses it
(decision 0004's amendment), and Elo covers only later games and the
playoffs.

A line becomes a win chance as `Φ(spread_line / divisor)`
(`SPREAD_SIGMA` in `core/src/sim.rs`). The divisor was 13.45, about how
far final margins spread around the line. But margins bunch at 3 and 7
instead of following a bell curve, so that read favorites too
cautiously: the ones it called 77% won 82%. On 2026-12-05 the divisor
was picked again on 2005 to 2014 and checked on 2015 to 2025, the
seasons it had not seen:

| Divisor | Brier, 2005 to 2014 | Brier, 2015 to 2025 | Slope, 2015 to 2025 |
| --- | --- | --- | --- |
| 13.45 | 0.20901 | 0.21196 | 1.21 |
| 12 | 0.20843 | 0.21143 | 1.07 |
| **11.5** | 0.20838 | 0.21138 | 1.03 |
| 11 | 0.20843 | 0.21142 | 0.98 |
| 10.5 | 0.20859 | 0.21158 | 0.93 |

A slope of 1 means an 80% call wins 80% of the time; over 1 is too
cautious. **11.5** has the best Brier score on the earlier seasons and is
calibrated on the later ones, so it is the default. The gain per game is
small, but a 7-point favorite now reads 73% instead of 70%.
`the_line_is_calibrated_on_held_out_seasons` in
`core/src/backtest/single_games.rs` fails if the slope on 2015 to 2025
leaves 0.95 to 1.05, and [model-scorecard.md](model-scorecard.md) shows
the divisors side by side.

One thing got slightly worse: on the 243 playoff games the line now
scores 0.2225 (slope 0.87) against 0.2216 (slope 1.02) before. That is
too few games to fit a separate playoff divisor on, and simulated
playoff games use Elo, not the line; it was one more input for the
[playoff games](#playoff-games) tuning.

nflverse also publishes each game's moneylines, which give the market's
win chance directly once the bookmaker's margin is taken out. On the
5,295 games from 2006 to 2025 that have one, the moneyline scored 0.21066
(slope 1.03) and the line with divisor 11.5 scored 0.21053 (slope 1.02),
and averaging the two scored 0.21051. That is no gain, so the model keeps
reading only the spread, and `seasons.csv` and the live feed need no new
columns.

## Tuned for games two or more weeks out

The tuning above scored games one week ahead. But the betting line covers
this week and next, so the simulator only plays Elo games two or more
weeks after the ratings were frozen, plus the playoffs. Frozen ratings
were too sure that far out: games eight weeks ahead had a slope of 0.76.
On 2026-12-13 K, home field and the season regression were tuned again
with `bear_down_core::backtest::weeks_ahead`, on every regular-season game two
or more weeks out (pooled, the way the simulator uses them), on 2005 to
2014, and checked on 2015 to 2025:

| K, home field, regression | Brier, 2005 to 2014 (tuned) | Brier, 2015 to 2025 (checked) | Slope, 2015 to 2025 | Brier, 2019 to 2025 |
| --- | --- | --- | --- | --- |
| 20, 30, 1/3 (before) | 0.22661 | 0.23152 | 0.77 | 0.23120 |
| 20, 30, 0.4 | 0.22611 | 0.23075 | 0.83 | 0.23060 |
| 20, 30, 0.45 | 0.22590 | 0.23035 | 0.87 | 0.23033 |
| **20, 30, 0.5** | 0.22582 | 0.23011 | 0.92 | 0.23019 |
| 20, 30, 0.6 | 0.22602 | 0.23005 | 1.02 | 0.23029 |
| 18, 30, 0.5 | 0.22588 | 0.23004 | 0.98 | 0.23021 |
| 22, 30, 0.5 | 0.22587 | 0.23029 | 0.87 | 0.23028 |
| 20, 40, 0.5 | 0.22555 | 0.22993 | 0.92 | 0.23029 |

The season regression is the change that holds up: every block of
seasons picked one half or more (2010 to 2018, checked on 2019 to 2025,
picked 0.5 to 0.6 too), and one half takes the later seasons from 0.2315
to 0.2301 with the slope from 0.77 to 0.92. Keeping less of last season
is the same lesson as finding 1 of the
[prediction model plan](plans/2026-12-prediction-model.md): a rating is
an estimate, and the further out it is used the less of it to trust.

K stays at 20: 18 and 22 trade places from block to block. Home field
stays at 30: the older seasons prefer 40 to 48, but 2019 to 2025 still
score best at 30 to 35, as [above](#home-field).

The cost is one week ahead, where the betting line is used instead:
Elo on 2019 to 2025 scores 0.2213 against 0.2211 before. Playoff games
(243, scored with the ratings as they stand) moved from 0.2256 to
0.2263, inside the noise of so few games. On 2015 to 2025 alone they
score the same, 0.2176.

## Learning from the betting lines

The betting line covers this week and next; Elo covers every later game,
from results alone. So a team whose quarterback is out got the line for
two weeks and then its old rating again. Since 2026-12-14
([decision 0020](decisions/0020-ratings-learn-from-the-betting-lines.md))
each build moves every team's rating `EloParams::market_weight` = 0.75 of
the way toward what its lines for this week and next imply
(`bear_down_core::market`). The shift is rebuilt each build and results
update Elo alone, so it never compounds.

Scored with `bear_down_core::backtest::weeks_ahead` on regular-season
games two or more weeks out, pooled, tuned on 2005 to 2014 and checked on
2015 to 2025, with only the lines posted at the time:

| Weight, fading per extra week | Brier 2005 to 2014 | Brier 2015 to 2025 | Log loss 2015 to 2025 | Slope 2015 to 2025 |
| --- | --- | --- | --- | --- |
| 0 (Elo alone) | 0.22582 | 0.23011 | 0.6533 | 0.92 |
| 0.25 | 0.22430 | 0.22852 | 0.6499 | 0.95 |
| 0.5 | 0.22328 | 0.22746 | 0.6477 | 0.95 |
| 0.5, 0.9 | 0.22393 | 0.22816 | 0.6491 | 0.95 |
| 0.5, 0.8 | 0.22446 | 0.22869 | 0.6502 | 0.95 |
| **0.75** | 0.22276 | 0.22692 | 0.6466 | 0.92 |
| 0.9 | 0.22267 | 0.22682 | 0.6465 | 0.90 |
| 1 | 0.22270 | 0.22685 | 0.6466 | 0.88 |
| 1.25 | 0.22307 | 0.22723 | 0.6477 | 0.83 |

The issue that asked for this expected the shift to fade. It doesn't
need to: every fading rate tried scored worse than none, because what a
line knows about a team (an injury, a trade, real quality) mostly lasts.
0.75 to 1 tie on the earlier seasons; 0.75 is better calibrated, and on
the simulator's season odds it ties 1 on playoffs and is better
calibrated on Super Bowl odds
([decision 0020](decisions/0020-ratings-learn-from-the-betting-lines.md#evidence)).

Also tried and not adopted: folding a share of each week's line gap into
the ratings for good, as if the line were a result. With the shift
above, a 0.1 to 0.2 share took the later seasons from 0.2269 to 0.2263,
but it changes every rating's history, the margin multiplier's input and
the one-week-ahead scores, for a gain a fifth the size of the shift's.
It is worth another look if the shift alone stops being enough.

`rating_sd` was tried at 75 and 105 with the shift: 90 still has the
best balance of playoff and Super Bowl calibration, so it stays.

## Checking it again

`tuned_defaults_beat_the_starting_values_on_recent_seasons` in
`core/src/elo.rs` fails if the defaults stop beating home field 48 on 2019
to 2025 one week ahead, stop beating a one-third regression by 0.001 on
games two or more weeks out on 2015 to 2025, or the margin multiplier
stops helping. After adding a season to
`seasons.csv`, rerun the grids with `brier_score` and update this file.

`bear_down backtest` (from the `bear_down` folder, `cargo run --release -p
bear_down_cli -- backtest`) reruns the wider checks and writes them to
[model-scorecard.md](model-scorecard.md): Elo and the betting line on every
game, Elo some weeks ahead, the line's divisor, and the simulator's playoff
and Super Bowl odds for every past week against what happened. Rerun it
after any change to the Elo parameters, the line or the simulator and
commit the new scorecard with the change.

## How unsure the ratings are

`EloParams::rating_sd` is how far each simulated season draws a team's
true strength around its rating
([decision 0013](decisions/0013-uncertain-team-strength.md)). It doesn't
change a rating or a single game's chance, so the Brier scores above don't
see it; it is tuned on the simulator's playoff odds for every team and
week (`bear_down backtest`, 4,000 seasons a week):

| Points | Brier, 2005 to 2014 (tuned) | Slope | Brier, 2015 to 2025 (checked) | Slope |
| --- | --- | --- | --- | --- |
| 0 (ratings exact) | 0.1272 | 0.76 | 0.1334 | 0.72 |
| 80 | 0.1257 | 0.88 | 0.1309 | 0.84 |
| 100 | 0.1254 | 0.93 | 0.1302 | 0.90 |
| 120 | 0.1253 | 0.99 | 0.1297 | 0.95 |

That table is from 2026-12-05, with a one-third regression, and the
default was **100**. 120 scored a hair better on playoff odds but
pushed Super Bowl odds past calibrated on the later seasons (slope 1.24
against 1.15).

On 2026-12-13 the regression became one half, which already keeps the ratings closer together, so the spread was tuned again
with it, the same way:

| Regression, points | Brier, 2005 to 2014 (tuned) | Log loss | Brier, 2015 to 2025 (checked) | Slope | Weeks 1 to 4 slope | Super Bowl slope |
| --- | --- | --- | --- | --- | --- | --- |
| 1/3, 100 (before) | 0.1253 | 0.3778 | 0.1301 | 0.88 | 0.83 | 1.14 |
| 1/2, 80 | 0.1248 | 0.3763 | 0.1288 | 0.90 | 0.90 | 1.13 |
| **1/2, 90** | 0.1248 | 0.3762 | 0.1285 | 0.92 | 0.95 | 1.17 |
| 1/2, 100 | 0.1248 | 0.3763 | 0.1284 | 0.95 | 1.00 | 1.23 |
| 1/2, 120 | 0.1249 | 0.3772 | 0.1283 | 1.01 | 1.09 | 1.32 |

80 to 110 tie on Brier on the earlier seasons; **90** has the best log
loss there, so it is the default. Over 100 the Super Bowl odds overshoot
on the later seasons again. On every season (the scorecard), playoff
odds went from Brier 0.1278 and slope 0.90 to 0.1268 and 0.94, and in
weeks 1 to 4, where Elo carries most games, from slope 0.87 to 0.99.
Super Bowl odds kept their Brier score (0.0283) with a slope of 1.04
against 1.02.

## Playoff games

Simulated playoff games past the ones with a line use Elo with home
field. Two changes were tried on 2026-12-14
([the prediction model plan](plans/2026-12-prediction-model.md), step 7),
each on Elo's chance just before the 243 playoff games from 2005 to 2025,
split into halves so a change has to win on both (the table is in
[model-scorecard.md](model-scorecard.md#playoff-games-rest-and-the-rating-gap)):

| Bye rest | Gap scale | Brier, 2005 to 2015 | Brier, 2016 to 2025 | Log loss, 2005 to 2015 | Log loss, 2016 to 2025 |
| --- | --- | --- | --- | --- | --- |
| 0 | 1 (before) | 0.2355 | 0.2171 | 0.6642 | 0.6237 |
| **20** | **1** | 0.2349 | 0.2161 | 0.6632 | 0.6214 |
| 40 | 1 | 0.2348 | 0.2153 | 0.6632 | 0.6197 |
| 0 | 0.8 | 0.2352 | 0.2193 | 0.6632 | 0.6292 |
| 0 | 1.2 | 0.2364 | 0.2160 | 0.6671 | 0.6202 |

- **A rest bonus for the bye team** (Elo points in its divisional-round
  game, on top of home field; 72 such games) wins on both halves, on
  both scores. Split by odd and even seasons, 10 to 40 points win on
  both too; split at 2014 instead of 2015, the earlier half is a hair
  worse (0.2367 to 0.2368 at 10 points). The simulator now uses **20**
  (`EloParams::bye_rest`), the smaller of the two winners, because the
  check below leans the other way. Like `rating_sd` it changes no rating
  and no single game's chance outside the simulator.
- **A smaller rating gap** in playoff games loses: the earlier seasons
  want it (scale 0.7 to 0.8), the later ones want a larger gap (1.2 to
  1.4). In the simulator, a scale of 0.5 to 0.85 improved Super Bowl odds'
  Brier score on both halves by up to 0.0002 but worsened log loss on the
  later half, so it is not adopted.

Checked on the simulator's Super Bowl odds for every team and week
(4,000 seasons a week): with 20 points of rest the Brier score (0.0284)
and log loss (0.1103) are unchanged, and the slope moves from 1.00 to
0.98, and from 0.79 to 0.77 in weeks 13 to 15. Late-season Super Bowl
odds still looked too sure; the next section checks that.

## Late-season Super Bowl odds

The scorecard's Super Bowl odds have a slope of 0.77 in weeks 13 to 15
and 0.80 in weeks 16 to 18, and teams given 30% or more won 2 of 23
times. On 2026-12-21 that was checked the same way as above: the
simulator's Super Bowl odds for every team and week of 2005 to 2025,
4,000 seasons a week, split into 2005 to 2015 and 2016 to 2025 so a
change has to win on both.

**Most of it is noise.** Only 21 champions are scored. Drawing the 21
seasons again with replacement 2,000 times, the weeks 13 to 15 slope
falls between 0.54 and 1.15 nine times in ten, and 15% of the draws
reach 1 or more (weeks 16 to 18: 0.60 to 1.15, 16%). The two halves
disagree too: in weeks 13 to 18 the earlier seasons have a slope of
0.61 and the later ones 1.09, so the later seasons, the ones closer to
today, are not too sure at all.

**Nothing tried wins on both halves.** Two shapes of extra spread, each
drawn once per simulated season for every team's playoff strength, on
top of `rating_sd`, so playoff odds don't move:

- *Flat*: the same extra spread whatever the week.
- *Growing*: an extra spread per square root of the regular-season weeks
  still to play, so it grows the further the playoffs are, as the issue
  suggested.

| Extra spread, Elo points | Brier, 2005 to 2015 | Brier, 2016 to 2025 | Log loss, 2005 to 2015 | Log loss, 2016 to 2025 | Slope, weeks 1 to 18 |
| --- | --- | --- | --- | --- | --- |
| None (the model) | 0.02899 | 0.02754 | 0.1169 | 0.0999 | 0.98 |
| Flat 30 | 0.02895 | 0.02752 | 0.1167 | 0.1000 | 0.99 |
| Flat 45 | 0.02889 | 0.02752 | 0.1161 | 0.1001 | 1.01 |
| Flat 60 | 0.02885 | 0.02750 | 0.1158 | 0.1002 | 1.03 |
| Flat 90 | 0.02877 | 0.02750 | 0.1145 | 0.1004 | 1.08 |
| Growing 10 a week | 0.02897 | 0.02753 | 0.1167 | 0.0999 | 0.99 |
| Growing 20 a week | 0.02891 | 0.02753 | 0.1165 | 0.1001 | 1.02 |
| Growing 30 a week | 0.02888 | 0.02752 | 0.1160 | 0.1001 | 1.06 |

The scores are weeks 13 to 18. Every row helps the Brier score on both
halves, but every one worsens log loss on the later half, the same split
the smaller playoff rating gap showed. The growing spread is worse than
the flat one: it barely reaches January while it makes the early weeks
less sure than they should be (weeks 1 to 4 slope 1.08 to 1.23 at 30).
So the model stays as it is.

Look again when a few more seasons are scored, or if the later half
starts to show the same miss: the flat spread is the shape to try
first.

