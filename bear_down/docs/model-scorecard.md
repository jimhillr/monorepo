# Model scorecard

How well bear_down's numbers would have predicted the 2005 to 2025 seasons. Generated 2026-12-21 by `bear_down backtest` (from the `bear_down` folder: `cargo run --release -p bear_down_cli -- backtest`); don't edit it by hand. What the numbers mean for the model is in [plans/2026-12-prediction-model.md](plans/2026-12-prediction-model.md).

- **Brier score:** the mean squared gap between the chance given and what happened. Lower is better; always saying 50% scores 0.25.
- **Log loss:** like the Brier score, but harder on confident misses.
- **Slope:** 1.00 is calibrated. Under 1 the odds are too extreme (overconfident); over 1 they are not confident enough.

## Single games

The home team's win chance just before each game.

| Source | Games | Brier score | Log loss | Slope |
| --- | --- | --- | --- | --- |
| Elo, every game | 5698 | 0.2196 | 0.6302 | 1.08 |
| Betting line | 5698 | 0.2100 | 0.6083 | 1.03 |
| Elo, games with a line | 5698 | 0.2196 | 0.6302 | 1.08 |
| Elo, playoff games | 243 | 0.2263 | 0.6439 | 1.11 |
| Betting line, playoff games | 243 | 0.2225 | 0.6351 | 0.87 |

### The betting line, from the favorite's side

| We said the favorite wins | Forecasts | Average said | Favorite won |
| --- | --- | --- | --- |
| 50.0% to 55.0% | 494 | 53.4% | 52.0% |
| 55.0% to 60.0% | 711 | 57.6% | 54.7% |
| 60.0% to 65.0% | 1693 | 61.4% | 60.6% |
| 65.0% to 70.0% | 808 | 67.8% | 66.8% |
| 70.0% to 75.0% | 870 | 72.8% | 75.5% |
| 75.0% to 80.0% | 382 | 78.1% | 77.2% |
| 80.0% to 85.0% | 374 | 81.8% | 82.1% |
| 85.0% to 90.0% | 283 | 87.7% | 87.8% |
| 90.0% to 100.0% | 83 | 92.7% | 96.4% |

### The line's divisor

A line becomes a win chance as `Φ(spread / divisor)`; the model uses 11.5. A better value has to win on both halves of the seasons.

| Divisor | Brier, earlier half | Brier, later half | Log loss, earlier | Log loss, later |
| --- | --- | --- | --- | --- |
| 10.5 | 0.21048 | 0.20986 | 0.6088 | 0.6087 |
| 11 | 0.21028 | 0.20974 | 0.6083 | 0.6084 |
| 11.5 | 0.21019 | 0.20974 | 0.6081 | 0.6085 |
| 12 | 0.21021 | 0.20983 | 0.6082 | 0.6088 |
| 13.45 | 0.21068 | 0.21047 | 0.6097 | 0.6106 |
| 15 | 0.21163 | 0.21154 | 0.6123 | 0.6134 |

### Playoff games: rest and the rating gap

Elo on playoff games with a rest bonus for a team coming off a bye (divisional round only) and the two teams' rating gap scaled, home field aside. The simulator uses a bonus of 20 and a scale of 1. A change has to win on both halves of the seasons.

| Bye rest | Gap scale | Brier, earlier half | Brier, later half | Log loss, earlier | Log loss, later |
| --- | --- | --- | --- | --- | --- |
| 0 | 1 | 0.2355 | 0.2171 | 0.6642 | 0.6237 |
| 20 | 1 | 0.2349 | 0.2161 | 0.6632 | 0.6214 |
| 40 | 1 | 0.2348 | 0.2153 | 0.6632 | 0.6197 |
| 0 | 0.8 | 0.2352 | 0.2193 | 0.6632 | 0.6292 |
| 0 | 1.2 | 0.2364 | 0.2160 | 0.6671 | 0.6202 |
| 20 | 0.8 | 0.2345 | 0.2180 | 0.6617 | 0.6264 |

## Ratings, weeks ahead

Ratings frozen before a week, predicting regular-season games that many weeks later. The simulator plays every game past next week with today's ratings, so these are the chances it uses. They are Elo moved part of the way toward what the betting lines for that week and the next say about each team (decision 0020); Elo alone is beside them.

| Weeks ahead | Games | Brier, with the lines | Brier, Elo alone | Slope, with the lines | Slope, Elo alone |
| --- | --- | --- | --- | --- | --- |
| 0 | 5455 | 0.2054 | 0.2193 | 1.29 | 1.08 |
| 1 | 5120 | 0.2123 | 0.2203 | 1.12 | 1.06 |
| 2 | 4785 | 0.2189 | 0.2215 | 1.03 | 1.05 |
| 3 | 4453 | 0.2194 | 0.2228 | 1.03 | 1.03 |
| 4 | 4140 | 0.2209 | 0.2248 | 1.01 | 1.00 |
| 5 | 3840 | 0.2219 | 0.2256 | 1.00 | 1.00 |
| 6 | 3543 | 0.2234 | 0.2273 | 0.98 | 0.98 |
| 7 | 3249 | 0.2246 | 0.2284 | 0.97 | 0.96 |
| 8 | 2955 | 0.2276 | 0.2307 | 0.91 | 0.94 |
| 9 | 2669 | 0.2273 | 0.2304 | 0.92 | 0.95 |
| 10 | 2372 | 0.2275 | 0.2316 | 0.95 | 0.95 |
| 11 | 2064 | 0.2295 | 0.2322 | 0.92 | 0.96 |
| 12 | 1740 | 0.2346 | 0.2369 | 0.80 | 0.83 |
| 13 | 1412 | 0.2346 | 0.2365 | 0.80 | 0.85 |
| 14 | 1087 | 0.2380 | 0.2368 | 0.73 | 0.88 |
| 15 | 751 | 0.2395 | 0.2398 | 0.64 | 0.72 |

## Season odds

Every team's odds before each week, from 4000 simulated seasons built only on what was known then (results before the week, betting lines for it and the next), against what happened. These are the numbers at the top of the page.

### Making the playoffs

| Weeks | Team-weeks | Brier score | Log loss | Slope |
| --- | --- | --- | --- | --- |
| 1 to 4 | 2688 | 0.1865 | 0.5476 | 0.95 |
| 5 to 8 | 2688 | 0.1422 | 0.4320 | 1.03 |
| 9 to 12 | 2688 | 0.1160 | 0.3520 | 0.91 |
| 13 to 15 | 2016 | 0.0884 | 0.2675 | 0.84 |
| 16 to 18 | 1504 | 0.0476 | 0.1484 | 0.90 |
| 1 to 18 | 11584 | 0.1248 | 0.3748 | 0.94 |

Always saying the base rate scores 0.2387.

| We said | Forecasts | Average said | Made the playoffs |
| --- | --- | --- | --- |
| 0.0% to 5.0% | 2839 | 1.0% | 0.8% |
| 5.0% to 10.0% | 666 | 7.4% | 10.1% |
| 10.0% to 20.0% | 1117 | 14.8% | 17.6% |
| 20.0% to 30.0% | 963 | 24.9% | 27.4% |
| 30.0% to 40.0% | 890 | 34.8% | 33.9% |
| 40.0% to 50.0% | 847 | 44.9% | 44.5% |
| 50.0% to 60.0% | 761 | 54.8% | 54.0% |
| 60.0% to 70.0% | 678 | 65.0% | 61.2% |
| 70.0% to 80.0% | 656 | 74.9% | 72.6% |
| 80.0% to 90.0% | 618 | 85.0% | 83.3% |
| 90.0% to 95.0% | 346 | 92.5% | 91.3% |
| 95.0% to 100.0% | 1203 | 99.0% | 99.3% |

### Winning the Super Bowl

| Weeks | Team-weeks | Brier score | Log loss | Slope |
| --- | --- | --- | --- | --- |
| 1 to 4 | 2688 | 0.0290 | 0.1189 | 1.08 |
| 5 to 8 | 2688 | 0.0286 | 0.1111 | 1.07 |
| 9 to 12 | 2688 | 0.0277 | 0.1035 | 1.12 |
| 13 to 15 | 2016 | 0.0283 | 0.1100 | 0.77 |
| 16 to 18 | 1504 | 0.0282 | 0.1062 | 0.80 |
| 1 to 18 | 11584 | 0.0284 | 0.1103 | 0.98 |

Always saying the base rate scores 0.0303.

| We said | Forecasts | Average said | Won it |
| --- | --- | --- | --- |
| 0.0% to 1.0% | 5746 | 0.2% | 0.2% |
| 1.0% to 2.0% | 1376 | 1.4% | 1.2% |
| 2.0% to 5.0% | 2068 | 3.2% | 3.2% |
| 5.0% to 10.0% | 1337 | 7.2% | 8.5% |
| 10.0% to 15.0% | 580 | 12.1% | 14.5% |
| 15.0% to 20.0% | 284 | 17.1% | 11.6% |
| 20.0% to 30.0% | 170 | 23.4% | 21.8% |
| 30.0% to 100.0% | 23 | 36.8% | 8.7% |

## In-game win chances

The home team's chance of winning a game in progress, from the score, the time left, who has the ball and the pregame line (`bear_down_core::live_chance`). It is scored on every game's score at nine points on the clock, from 50 minutes left to the last minute, from nflverse play-by-play (`core/fixtures/live-snapshots.csv`, written by `bear_down live-snapshots`). The spread is 15 points over a whole game, the ball is worth 3.25 points and the clock counts 300 seconds longer than it is, picked on the 2011 to 2018 seasons; these rows are 2019 to 2025, which the picking never saw.

| Source | Snapshots | Brier score | Log loss | Slope |
| --- | --- | --- | --- | --- |
| This model | 17640 | 0.1267 | 0.3884 | 1.04 |
| The pregame line alone | 17640 | 0.2120 | 0.6142 | 1.43 |
| nflverse's own estimate | 17640 | 0.1202 | 0.3687 | 1.02 |

nflverse's estimate also knows the down, the distance, the field position and the timeouts, which the live scores we show don't carry; it is here as the bar to aim at.

### By part of the game

| Time left | Snapshots | Brier score | Log loss | Slope |
| --- | --- | --- | --- | --- |
| First quarter | 1960 | 0.2031 | 0.5929 | 1.10 |
| Second quarter | 3920 | 0.1688 | 0.5079 | 1.06 |
| Third quarter | 3920 | 0.1276 | 0.3988 | 1.00 |
| Fourth quarter, before the last 5 minutes | 1960 | 0.1063 | 0.3381 | 0.98 |
| Last 5 minutes | 5880 | 0.0792 | 0.2505 | 1.07 |

### What it said against what happened

| We said the home team wins | Snapshots | Average said | Home team won |
| --- | --- | --- | --- |
| 0.0% to 10.0% | 2884 | 2.8% | 3.2% |
| 10.0% to 20.0% | 1213 | 14.9% | 14.1% |
| 20.0% to 30.0% | 1275 | 25.0% | 24.8% |
| 30.0% to 40.0% | 1248 | 35.0% | 32.1% |
| 40.0% to 50.0% | 1304 | 45.3% | 42.1% |
| 50.0% to 60.0% | 1390 | 54.9% | 54.2% |
| 60.0% to 70.0% | 1432 | 65.0% | 66.3% |
| 70.0% to 80.0% | 1510 | 74.9% | 75.5% |
| 80.0% to 90.0% | 1446 | 85.1% | 86.7% |
| 90.0% to 100.0% | 3938 | 97.3% | 97.6% |

### The fitted numbers and their neighbors

A change has to win on both halves of the seasons.

| Spread | Ball | Extra seconds | Log loss, earlier | Log loss, later |
| --- | --- | --- | --- | --- |
| 15 | 3.25 | 300 | 0.3902 | 0.3884 |
| 14 | 3.25 | 300 | 0.3909 | 0.3885 |
| 16 | 3.25 | 300 | 0.3907 | 0.3894 |
| 15 | 0 | 300 | 0.3966 | 0.3950 |
| 15 | 4.25 | 300 | 0.3908 | 0.3890 |
| 15 | 3.25 | 0 | 0.4142 | 0.4073 |
| 15 | 3.25 | 600 | 0.3934 | 0.3931 |
