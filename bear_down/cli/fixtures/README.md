# CLI fixtures

- `injuries.csv`: a few rows in the column layout of nflverse's
  [`injuries`](https://github.com/nflverse/nflverse-data/releases/tag/injuries)
  release (CC-BY-4.0), for `src/injuries.rs`. The injuries and statuses are
  made up for the tests; the 2023 and week 14 rows check that only the
  current season's current week is kept, and the quoted injury checks the
  CSV reader. The player ids are fake.
- `compute/games.csv`: the 2025 regular season from
  [`core/fixtures/seasons.csv`](../../core/fixtures/seasons.csv), with week
  18's scores and results blanked so the week is still to play, for
  `bear_down compute` (`src/compute/`). Its tests fill in `2025_18_CAR_TB`'s
  real score to stand for nflverse catching up with a final.
