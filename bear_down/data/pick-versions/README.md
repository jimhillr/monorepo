# Versions of the picks

One version of Bear Down's proven picks has two files here: `<version>.toml`,
what it proves in each week of five past seasons, and `<version>.csv`, every
answer it proves. The rules are in
[decision 0030](../../docs/decisions/0030-picks-have-versions-and-a-score.md).

Version 1 has no files. It is the estimated picks, which prove nothing; their
changes are dated in `MODEL_VERSION` (`bear_down/core/src/lib.rs`).

## Add a version

Any change that gives a different answer to a question scored here is a new
version. A test on every pull request fails if the answers change and the
version doesn't.

1. In [`clinch/src/version.rs`](../../clinch/src/version.rs), add a constant
   and point `PROVEN` at it. Raise the first number when a rule of what
   counts as proven changes, the yearly curve included (that needs Jim's yes), the second when the same
   rules settle more games.
2. Score it, then compare it with the one before. From `bear_down`:

   ```sh
   cargo run --release -p bear_down_clinch_truth -- score
   cargo run --release -p bear_down_clinch_truth -- compare 4.0 4.1
   ```

3. Commit both files, and put what `compare` prints in the pull request. It
   exits 1 when the new version may not replace the old one.

Scoring takes about 40 minutes on 4 cores. It stops on how much work a
search takes, not on a clock, so every machine gets the same counts. Only
`slowest_week_seconds` differs.

## Go back

Point `PROVEN` at the version before and open a pull request. A version the
site has used stays in the code until the one after it has been replaced too,
so that one line is enough. 2.0 to 3.1 were never on the site: their scores
are here to compare with, and their code is gone.
