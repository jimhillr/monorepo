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
| Betting line | 5698 | 0.2100 | 0.6083 | 1.03 |
| Elo, games with a line | 5698 | 0.2197 | 0.6304 | 0.95 |
| Elo, playoff games | 243 | 0.2256 | 0.6424 | 1.04 |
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
| 1 to 4 | 2688 | 0.1922 | 0.5632 | 0.87 |
| 5 to 8 | 2688 | 0.1470 | 0.4459 | 0.98 |
| 9 to 12 | 2688 | 0.1180 | 0.3598 | 0.90 |
| 13 to 15 | 2016 | 0.0894 | 0.2706 | 0.82 |
| 16 to 18 | 1504 | 0.0477 | 0.1487 | 0.90 |
| 1 to 18 | 11584 | 0.1278 | 0.3841 | 0.90 |

Always saying the base rate scores 0.2387.

| We said | Forecasts | Average said | Made the playoffs |
| --- | --- | --- | --- |
| 0.0% to 5.0% | 2797 | 1.0% | 1.2% |
| 5.0% to 10.0% | 713 | 7.4% | 9.1% |
| 10.0% to 20.0% | 1113 | 15.0% | 19.0% |
| 20.0% to 30.0% | 963 | 24.9% | 27.4% |
| 30.0% to 40.0% | 907 | 34.9% | 36.4% |
| 40.0% to 50.0% | 827 | 44.8% | 43.0% |
| 50.0% to 60.0% | 757 | 54.9% | 52.4% |
| 60.0% to 70.0% | 694 | 65.0% | 60.7% |
| 70.0% to 80.0% | 662 | 75.0% | 71.9% |
| 80.0% to 90.0% | 607 | 85.0% | 83.4% |
| 90.0% to 95.0% | 351 | 92.6% | 88.9% |
| 95.0% to 100.0% | 1193 | 99.0% | 99.3% |

### Winning the Super Bowl

| Weeks | Team-weeks | Brier score | Log loss | Slope |
| --- | --- | --- | --- | --- |
| 1 to 4 | 2688 | 0.0290 | 0.1189 | 1.06 |
| 5 to 8 | 2688 | 0.0284 | 0.1101 | 1.14 |
| 9 to 12 | 2688 | 0.0275 | 0.1027 | 1.20 |
| 13 to 15 | 2016 | 0.0281 | 0.1083 | 0.83 |
| 16 to 18 | 1504 | 0.0283 | 0.1063 | 0.80 |
| 1 to 18 | 11584 | 0.0283 | 0.1096 | 1.02 |

Always saying the base rate scores 0.0303.

| We said | Forecasts | Average said | Won it |
| --- | --- | --- | --- |
| 0.0% to 1.0% | 5687 | 0.2% | 0.1% |
| 1.0% to 2.0% | 1447 | 1.4% | 0.9% |
| 2.0% to 5.0% | 2064 | 3.3% | 3.3% |
| 5.0% to 10.0% | 1323 | 7.1% | 8.3% |
| 10.0% to 15.0% | 583 | 12.2% | 13.4% |
| 15.0% to 20.0% | 287 | 17.1% | 16.4% |
| 20.0% to 30.0% | 175 | 23.4% | 21.1% |
| 30.0% to 100.0% | 18 | 32.3% | 0.0% |
