# bear_down_clinch_truth

Holds what the magic number calculator ([`clinch/`](../clinch/README.md))
publishes against every way the games left can go. It is the ground truth
in point 6 of
[decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md).
Nothing here ships.

The diagram shows how an answer is judged without trusting the calculator.

```mermaid
flowchart LR
    accTitle: How a published answer is held against the truth
    accDescr: The calculator's published answers are read as promises in the page's words. Separately, every finish is played through the standings code to see where each team ends. A promise a finish breaks is reported with that finish.
    C[clinch: published answers] --> P[promise: what they say, in the page's words]
    F[finish: every way the games can go] --> S[core: the standings code]
    S --> T[places: where each team ends]
    P --> J{Does any finish break it?}
    T --> J
    J -->|yes| B[Broken, with the finish]
    J -->|no| K[Kept]
```

Two things keep it independent. Where a team ends comes from the standings
code in [`core/`](../core/) alone, with a coin toss played every way it can
fall ([`places.rs`](src/places.rs)). And what an answer means is written
again from the page's words ([`promise.rs`](src/promise.rs)), not taken
from the calculator's own list of claims.

## Getting Started

The short versions are the crate's tests, and run on every pull request:

```sh
cd bear_down
cargo test -p bear_down_clinch_truth
```

The long ones are a command. Name a check, and years if not all of them:

```sh
cargo run --release -p bear_down_clinch_truth -- last-week 2024 2025
```

| Check | What it plays | On pull requests |
| --- | --- | --- |
| `last-week` | All 43,046,721 finishes (3 to the power 16) of each season's last week since 2002, without 2022 | The 65,536 with no tie, every season |
| `lemmas` | Lemmas 1 to 6 and Theorem A on each last week's 65,536 finishes with no tie, each with one game changed | Three seasons |
| `short` | Made-up seasons of one and two games a team, everyone 0-0, each of the 65,536 finishes with no tie | One of each length |
| `drawn` | 1,000 random finishes before every week of every season | Four weeks, 500 each |
| `aimed` | Finishes built to reach each set of magic numbers and no more, 40 for each set, before each of a season's last three weeks. A random finish almost never has eight rivals lose just enough | One week, 6 for each set |
| `score` | Every game of every week of five seasons, asked for all 32 teams: how many the picks in use prove, and whether each answer is right | Four weeks |
| `numbers` | Nothing. It counts why each magic number before the last three weeks isn't lower, in the calculator's own words ([clinch/README.md](../clinch/README.md#how-low-a-number-is)) | One week |
| `compare` | Two scored versions of the picks: whether the newer may replace the older | On the committed scores |
| `forward` | Real seasons played on from every week to their real end | Two seasons, last four weeks |

It exits 1 when an answer is wrong, and prints the finish that shows it. It
exits 1 for a "missed" answer too.

`score` writes its two files to
[`data/pick-versions/`](../data/pick-versions/README.md)
([decision 0030](../docs/decisions/0030-picks-have-versions-and-a-score.md)).
The pages show nothing of it.

## Reading a report

| Word | Means |
| --- | --- |
| broken | A published answer some finish breaks. Always a bug, never acceptable |
| tight | One step stronger (a win fewer, a number one lower, a goal it calls open) and some finish breaks it, so the answer says no less than it could |
| say the same | One step stronger is true, but only because it is about the same finishes. With two rivals to pass, one number can be lower on paper when the other already asks for as much |
| too cautious | One step stronger is true, and some finish it is about comes down to strength of victory or schedule, which the search can't always prove yet ([decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md)) |
| missed | One step stronger is true and none of that explains it. The answer is right and asks for more than it needs, so it is a bug |
| not known | Nothing broke the stronger statement, and not every finish was played |

A made-up season has so many coin tosses that only 4 ways of tossing them
are played for each conference in a finish. Each is a real way it can end,
so a right answer never looks wrong.
