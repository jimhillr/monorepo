# Model scorecard

How well bear_down's numbers would have predicted the 2005 to 2025 seasons. Generated 2026-12-13 by `bear_down backtest` (from the `bear_down` folder: `cargo run --release -p bear_down_cli -- backtest`); don't edit it by hand. What the numbers mean for the model is in [plans/2026-12-prediction-model.md](plans/2026-12-prediction-model.md).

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

## Elo, weeks ahead

Ratings frozen before a week, predicting regular-season games that many weeks later. The simulator plays every later game with today's ratings, so these are the chances it uses.

| Weeks ahead | Games | Brier score | Log loss | Slope |
| --- | --- | --- | --- | --- |
| 0 | 5455 | 0.2193 | 0.6295 | 1.08 |
| 1 | 5120 | 0.2203 | 0.6319 | 1.06 |
| 2 | 4785 | 0.2215 | 0.6347 | 1.05 |
| 3 | 4453 | 0.2228 | 0.6376 | 1.03 |
| 4 | 4140 | 0.2248 | 0.6418 | 1.00 |
| 5 | 3840 | 0.2256 | 0.6436 | 1.00 |
| 6 | 3543 | 0.2273 | 0.6470 | 0.98 |
| 7 | 3249 | 0.2284 | 0.6496 | 0.96 |
| 8 | 2955 | 0.2307 | 0.6544 | 0.94 |
| 9 | 2669 | 0.2304 | 0.6541 | 0.95 |
| 10 | 2372 | 0.2316 | 0.6562 | 0.95 |
| 11 | 2064 | 0.2322 | 0.6574 | 0.96 |
| 12 | 1740 | 0.2369 | 0.6670 | 0.83 |
| 13 | 1412 | 0.2365 | 0.6656 | 0.85 |
| 14 | 1087 | 0.2368 | 0.6658 | 0.88 |
| 15 | 751 | 0.2398 | 0.6725 | 0.72 |

## Season odds

Every team's odds before each week, from 4000 simulated seasons built only on what was known then (results before the week, betting lines for it and the next), against what happened. These are the numbers at the top of the page.

### Making the playoffs

| Weeks | Team-weeks | Brier score | Log loss | Slope |
| --- | --- | --- | --- | --- |
| 1 to 4 | 2688 | 0.1904 | 0.5581 | 0.99 |
| 5 to 8 | 2688 | 0.1452 | 0.4412 | 1.02 |
| 9 to 12 | 2688 | 0.1172 | 0.3568 | 0.91 |
| 13 to 15 | 2016 | 0.0892 | 0.2701 | 0.83 |
| 16 to 18 | 1504 | 0.0476 | 0.1485 | 0.90 |
| 1 to 18 | 11584 | 0.1268 | 0.3810 | 0.94 |

Always saying the base rate scores 0.2387.

| We said | Forecasts | Average said | Made the playoffs |
| --- | --- | --- | --- |
| 0.0% to 5.0% | 2742 | 0.9% | 1.0% |
| 5.0% to 10.0% | 688 | 7.4% | 7.7% |
| 10.0% to 20.0% | 1091 | 14.9% | 18.0% |
| 20.0% to 30.0% | 983 | 24.7% | 26.6% |
| 30.0% to 40.0% | 972 | 34.8% | 34.0% |
| 40.0% to 50.0% | 870 | 44.9% | 46.9% |
| 50.0% to 60.0% | 801 | 54.8% | 51.7% |
| 60.0% to 70.0% | 690 | 65.0% | 63.3% |
| 70.0% to 80.0% | 649 | 74.9% | 72.3% |
| 80.0% to 90.0% | 577 | 85.0% | 84.1% |
| 90.0% to 95.0% | 343 | 92.6% | 90.1% |
| 95.0% to 100.0% | 1178 | 99.0% | 99.2% |

### Winning the Super Bowl

| Weeks | Team-weeks | Brier score | Log loss | Slope |
| --- | --- | --- | --- | --- |
| 1 to 4 | 2688 | 0.0290 | 0.1202 | 1.20 |
| 5 to 8 | 2688 | 0.0284 | 0.1107 | 1.20 |
| 9 to 12 | 2688 | 0.0276 | 0.1031 | 1.22 |
| 13 to 15 | 2016 | 0.0282 | 0.1097 | 0.80 |
| 16 to 18 | 1504 | 0.0283 | 0.1070 | 0.78 |
| 1 to 18 | 11584 | 0.0283 | 0.1105 | 1.04 |

Always saying the base rate scores 0.0303.

| We said | Forecasts | Average said | Won it |
| --- | --- | --- | --- |
| 0.0% to 1.0% | 5430 | 0.2% | 0.2% |
| 1.0% to 2.0% | 1490 | 1.4% | 0.7% |
| 2.0% to 5.0% | 2258 | 3.3% | 3.2% |
| 5.0% to 10.0% | 1405 | 7.1% | 8.4% |
| 10.0% to 15.0% | 571 | 12.2% | 14.7% |
| 15.0% to 20.0% | 267 | 17.2% | 13.9% |
| 20.0% to 30.0% | 150 | 23.4% | 20.7% |
| 30.0% to 100.0% | 13 | 32.1% | 0.0% |
