# CLI fixtures

- `injuries.csv`: a few rows in the column layout of nflverse's
  [`injuries`](https://github.com/nflverse/nflverse-data/releases/tag/injuries)
  release (CC-BY-4.0), for `src/injuries.rs`. The injuries and statuses are
  made up for the tests; the 2023 and week 14 rows check that only the
  current season's current week is kept, and the quoted injury checks the
  CSV reader. The player ids are fake.
