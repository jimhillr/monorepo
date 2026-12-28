# Refit the yearly win chances

- **Kind:** recurring, once a year: after the Super Bowl and before week 1
- **Status:** next due after the Super Bowl of the 2026 season (February 2027)
- **Time:** about an hour, most of it scoring, and a pull request
- **Cost:** $0
- **Who:** an agent or anyone with a clone. No schedule runs it yet
  ([to-do](../../issues/yearly-curve-refit-on-the-job-runner.md))

## What it's for

[`curve.toml`](../../data/yearly-curve/curve.toml) says how often a team wins,
given the two records and who is at home
([decision 0027](../decisions/0027-a-pick-is-proven-from-stated-axioms.md),
point 3). It covers the last 25 finished seasons and stays fixed for a whole
season. Once a year the newest season comes in and the oldest goes out.

Running it at any other time is safe and changes nothing, unless nflverse has
corrected an old score: a season counts only once its Super Bowl has a score.
**Don't land a change to the file while a season is being played.**

## Steps

1. From the `bear_down` folder, on a new branch, run this. It downloads
   nflverse's `games.csv` and rewrites both files in `data/yearly-curve/`.

   ```sh
   cargo run --release -p bear_down_cli -- curve
   ```

2. Read the diff of `curve.toml`. The seasons move by one and each number
   moves a little. A number that moved by more than two of its standard errors
   needs a look at the data before anything else.
3. Run the tests. Two hold the numbers written in the decision and the plan,
   so they fail in a new year:

   ```sh
   cargo test -p bear_down_clinch curve
   cargo test -p bear_down_cli curve::
   ```

4. Put the new numbers in those tests, in sections 6 and 7 of
   [the proof](../user/how-we-pick-proof.md), and in a dated note under point 3
   of the decision.
5. Give the picks a new version and score it
   ([steps](../../data/pick-versions/README.md)): the curve is one of their
   rules, so the first number goes up.
6. Open a pull request with the old and the new numbers side by side.

## Verify

`the_committed_curve_is_what_its_games_give` passes: it fits the committed
games again and compares every digit.

## Undo

Revert the pull request. The file is all there is.
