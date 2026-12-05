# Model scorecard

How well bear_down's numbers would have predicted the 2005 to 2025 seasons. Generated 2026-12-05 by `bear_down backtest` (from the `bear_down` folder: `cargo run --release -p bear_down_cli -- backtest`); don't edit it by hand. What the numbers mean for the model is in [plans/2026-12-prediction-model.md](plans/2026-12-prediction-model.md).

- **Brier score:** the mean squared gap between the chance given and what happened. Lower is better; always saying 50% scores 0.25.
- **Log loss:** like the Brier score, but harder on confident misses.
- **Slope:** 1.00 is calibrated. Under 1 the odds are too extreme (overconfident); over 1 they are not confident enough.

## Single games

The home team's win chance just before each game.

| Source | Games | Brier score | Log loss | Slope |
| --- | --- | --- | --- | --- |
| Elo, every game | 5698 | 0.2197 | 0.6304 | 0.95 |
| Betting line | 5698 | 0.2106 | 0.6101 | 1.21 |
| Elo, games with a line | 5698 | 0.2197 | 0.6304 | 0.95 |
| Elo, playoff games | 243 | 0.2256 | 0.6424 | 1.04 |
| Betting line, playoff games | 243 | 0.2216 | 0.6333 | 1.02 |

### The betting line, from the favorite's side

| We said the favorite wins | Forecasts | Average said | Favorite won |
| --- | --- | --- | --- |
| 50.0% to 55.0% | 640 | 53.3% | 52.7% |
| 55.0% to 60.0% | 1446 | 58.1% | 56.6% |
| 60.0% to 65.0% | 1136 | 61.6% | 64.3% |
| 65.0% to 70.0% | 1109 | 68.1% | 71.8% |
| 70.0% to 75.0% | 492 | 72.5% | 75.3% |
| 75.0% to 80.0% | 478 | 77.3% | 82.3% |
| 80.0% to 85.0% | 211 | 82.7% | 85.5% |
| 85.0% to 90.0% | 168 | 86.5% | 92.9% |
| 90.0% to 100.0% | 18 | 93.0% | 88.9% |

### The line's divisor

A line becomes a win chance as `Φ(spread / divisor)`; the model uses 13.45. A better value has to win on both halves of the seasons.

| Divisor | Brier, earlier half | Brier, later half | Log loss, earlier | Log loss, later |
| --- | --- | --- | --- | --- |
| 11 | 0.21028 | 0.20974 | 0.6083 | 0.6084 |
| 12 | 0.21021 | 0.20983 | 0.6082 | 0.6088 |
| 13 | 0.21048 | 0.21022 | 0.6091 | 0.6099 |
| 13.45 | 0.21068 | 0.21047 | 0.6097 | 0.6106 |
| 14 | 0.21098 | 0.21081 | 0.6105 | 0.6115 |
| 15 | 0.21163 | 0.21154 | 0.6123 | 0.6134 |

## Elo, weeks ahead

Ratings frozen before a week, predicting regular-season games that many weeks later. The simulator plays every later game with today's ratings, so these are the chances it uses.

| Weeks ahead | Games | Brier score | Log loss | Slope |
| --- | --- | --- | --- | --- |
| 0 | 5455 | 0.2194 | 0.6299 | 0.95 |
| 1 | 5120 | 0.2207 | 0.6327 | 0.93 |
| 2 | 4785 | 0.2220 | 0.6359 | 0.91 |
| 3 | 4453 | 0.2235 | 0.6391 | 0.89 |
| 4 | 4140 | 0.2256 | 0.6436 | 0.86 |
| 5 | 3840 | 0.2263 | 0.6454 | 0.85 |
| 6 | 3543 | 0.2283 | 0.6494 | 0.83 |
| 7 | 3249 | 0.2296 | 0.6526 | 0.80 |
| 8 | 2955 | 0.2324 | 0.6585 | 0.76 |
| 9 | 2669 | 0.2322 | 0.6584 | 0.76 |
| 10 | 2372 | 0.2330 | 0.6595 | 0.76 |
| 11 | 2064 | 0.2337 | 0.6609 | 0.76 |
| 12 | 1740 | 0.2384 | 0.6709 | 0.66 |
| 13 | 1412 | 0.2376 | 0.6686 | 0.68 |
| 14 | 1087 | 0.2383 | 0.6694 | 0.68 |
| 15 | 751 | 0.2424 | 0.6789 | 0.55 |

## Season odds

Every team's odds before each week, from 4000 simulated seasons built only on what was known then (results before the week, betting lines for it and the next), against what happened. These are the numbers at the top of the page.

### Making the playoffs

| Weeks | Team-weeks | Brier score | Log loss | Slope |
| --- | --- | --- | --- | --- |
| 1 to 4 | 2688 | 0.1924 | 0.5637 | 0.88 |
| 5 to 8 | 2688 | 0.1473 | 0.4470 | 0.99 |
| 9 to 12 | 2688 | 0.1180 | 0.3601 | 0.91 |
| 13 to 15 | 2016 | 0.0894 | 0.2707 | 0.84 |
| 16 to 18 | 1504 | 0.0475 | 0.1475 | 0.95 |
| 1 to 18 | 11584 | 0.1279 | 0.3844 | 0.91 |

Always saying the base rate scores 0.2387.

| We said | Forecasts | Average said | Made the playoffs |
| --- | --- | --- | --- |
| 0.0% to 5.0% | 2760 | 1.0% | 1.2% |
| 5.0% to 10.0% | 721 | 7.5% | 8.6% |
| 10.0% to 20.0% | 1094 | 14.9% | 19.1% |
| 20.0% to 30.0% | 998 | 24.8% | 27.2% |
| 30.0% to 40.0% | 909 | 34.9% | 35.8% |
| 40.0% to 50.0% | 843 | 44.8% | 42.9% |
| 50.0% to 60.0% | 760 | 54.9% | 53.3% |
| 60.0% to 70.0% | 707 | 64.9% | 60.8% |
| 70.0% to 80.0% | 669 | 75.0% | 71.7% |
| 80.0% to 90.0% | 602 | 85.0% | 83.9% |
| 90.0% to 95.0% | 347 | 92.6% | 89.6% |
| 95.0% to 100.0% | 1174 | 98.9% | 99.3% |

### Winning the Super Bowl

| Weeks | Team-weeks | Brier score | Log loss | Slope |
| --- | --- | --- | --- | --- |
| 1 to 4 | 2688 | 0.0290 | 0.1190 | 1.06 |
| 5 to 8 | 2688 | 0.0284 | 0.1102 | 1.15 |
| 9 to 12 | 2688 | 0.0275 | 0.1026 | 1.21 |
| 13 to 15 | 2016 | 0.0281 | 0.1084 | 0.82 |
| 16 to 18 | 1504 | 0.0283 | 0.1065 | 0.79 |
| 1 to 18 | 11584 | 0.0283 | 0.1097 | 1.02 |

Always saying the base rate scores 0.0303.

| We said | Forecasts | Average said | Won it |
| --- | --- | --- | --- |
| 0.0% to 1.0% | 5674 | 0.2% | 0.2% |
| 1.0% to 2.0% | 1443 | 1.4% | 0.9% |
| 2.0% to 5.0% | 2086 | 3.3% | 3.2% |
| 5.0% to 10.0% | 1318 | 7.1% | 8.4% |
| 10.0% to 15.0% | 582 | 12.1% | 13.4% |
| 15.0% to 20.0% | 291 | 17.1% | 16.2% |
| 20.0% to 30.0% | 173 | 23.5% | 22.0% |
| 30.0% to 100.0% | 17 | 32.4% | 0.0% |
