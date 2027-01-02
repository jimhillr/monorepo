# bear_down_clinch

What is guaranteed in a season: who has clinched, who is out, how many wins
a team still needs and its magic numbers, from the results, the games left
and the NFL's tiebreakers. No ratings, odds or simulation. It depends only
on [`bear_down/core`](../core/), and the [CLI](../cli/src/clinch/mod.rs)
puts its answers into the page's words.

Every answer carries a proof, and only a proven answer is published
([decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md)).
The picture shows the path of one answer.

```mermaid
flowchart LR
    accTitle: How a clinching answer is trusted
    accDescr: The search, which is not trusted, produces an answer and a certificate. The checker, which has no search in it, verifies the certificate with the standings code. A verified answer is published. One that fails is dropped and the build reports it.
    S[search, numbers, week: clever, not trusted] --> C[Fact and certificate]
    C --> K[check: small, proven]
    K -->|verified| P[Published]
    K -->|refused| D[Dropped, counted in tally]
```

## What a certificate is

A claim about **every finish** ("clinched", "out of reach", "2 wins
clinch", a magic number, a list of results that clinches, what else it
takes when winning out isn't enough, "no finish has this seed") carries a
tree
([`certificate.rs`](src/certificate.rs)). Each step names the lemma of
decision 0026 that allows it, and the checker
([`check.rs`](src/check.rs)) tests that lemma's condition:

| Step | Lemma | The checker verifies |
| --- | --- | --- |
| Own game | 5, a team's own better result never hurts | The game is the team's, the result is its worst still allowed (best for "out of reach"), and the move stays inside the claim's caps. Never for "no finish has this seed": another win can take the team past the seed, so that claim lists every way its own games can go |
| Split on a game | Every result is covered | A branch for each result still allowed, and no other |
| Records leaf | 1, records come first | The bounds on every record, added up again: no team that can still finish level or ahead is enough to keep the team out (or the teams already past it are enough). For "no finish has this seed", one of three: out for the seed, in for the next better one, or the seeds ahead of the team, counted in one go, can't add up to the seed |
| Settled leaf | 2, depth 2 is local | The team and every team that can finish level with it have all their games fixed. A rival the claim's own cap keeps below the team's record can't, so its games may stay open, and the finish played has it below (`kept_under` in [`rules.rs`](src/rules.rs)). One such finish is played through the standings code. Where a tie goes past conference record, the claim has to hold at the best and at the worst seed that tie can leave the team (`seed_range` in [`rules.rs`](src/rules.rs)) |
| Margin leaf | 3, strength margins are sums | As the settled leaf, for ties that go on to strength of victory or of schedule: the range of each margin, added up again with one term for each game left ([`margin.rs`](src/margin.rs)), stays on one side of zero |
| Capped leaf | The claim's own condition | A team is already past what the claim lets it finish on, so no finish here is covered |

A claim about **what one game can do** ("a Saints win is never worse for
the No. 1 seed than a Saints loss") is about pairs of finishes that differ
in that game alone ([`pair.rs`](src/pair.rs)). Its tree splits on the other
games, never on that one, and has no own-game step. Its leaves are the
records and margin leaves, for either finish of the pair, and three more:

| Step | Lemma | The checker verifies |
| --- | --- | --- |
| Untouched leaf | Theorem A | No team that can finish level with ours, nor ours, plays in the game, and each ends with as many wins over, and games against, both of its teams |
| Shift leaf | 3 | The teams level with ours have all their games fixed and none plays in the game, so only strength of victory and of schedule can differ. Either no margin moves, or the goal hangs on ties of two teams, winning one is never worse, and the better result moves no margin against us |
| Own-game leaf | 5 | The game is the team's own, and the better result is worth no less to it |

"It can matter" and "it depends" are finishes: the goal is worse off with
the supposedly better result, checked by playing both ends (`pair::ends`).
[`stake.rs`](src/stake.rs) puts the answers together for a game and a goal:
it can't matter, one side never hurts, it depends, it can matter one way,
or time ran out. The last is never shown as a proof.

Teams apart from ours and games that can't matter get no step of their
own. A leaf is where they are set aside, and the leaf's check is the test
of Lemma 1 and Theorem A: every team with a game still open has to be
apart, on bounds the checker adds up itself.

A claim about **some finish** ("not clinched", "not out of reach", "this
seed is still possible") carries that finish, a result for every game
left. The checker plays it through the standings code and reads its
value. A seed is taken off the page only by a verified "no finish has this
seed", so a seed whose finish rests on a tie we can't settle stays.

What each published fact means as claims is written once, in
[`claim.rs`](src/claim.rs). The search proves those claims and the checker
works them out again from the fact, so a certificate can't prove something
other than what the page says.

## What is trusted

The standings code in `core`, [`rules.rs`](src/rules.rs),
[`margin.rs`](src/margin.rs),
[`claim.rs`](src/claim.rs), [`check.rs`](src/check.rs) and the lemmas. Not
the search: [`search.rs`](src/search.rs), [`numbers.rs`](src/numbers.rs)
and [`week.rs`](src/week.rs) can be wrong, and the answer is then dropped,
not published. [`verify.rs`](src/verify.rs) is the only way the CLI asks (`needs`,
`needs_and_limits`, `state` and `possible_seeds`), and it builds its answers from the facts
that verified.

[`moves.rs`](src/moves.rs) and [`ledger.rs`](src/ledger.rs) work the answers
out again after each result of a game (a home win, an away win, a tie) and
take the side with the closer answer
([decision 0025](../docs/decisions/0025-a-scenario-for-every-magic-number.md)).
They read verified answers only, so what a result clinches or puts out of
reach is proven. In a game between two other teams the numbers against
those two are compared; in the team's own game, where no rival plays and
every number moves, the goal's magic number is. "Or a tie" is said only when
the tie's answer is no further off than the win's. Which of two open answers is closer is an order Jim chose,
not a proof. [`strength.rs`](src/strength.rs) counts what a game does to
strength of victory against one rival, for every finish that has the two
level, and shows a finish that comes down to it.

What is not proven yet, and which to-do does it:

- That some numbers two weeks out are **tight** (one fewer isn't enough): see
  [How low a number is](#how-low-a-number-is).
- What some games can do, mostly in wild card races with many teams level:
  the search runs out of time and nothing is said of them.
  [exact-12](../issues/exact-12-settle-more-games-in-time.md).
- Ties that go past strength of schedule, to points, stay open. They hold
  a fact back only when they can change the goal: level with the 49ers for
  the No. 1 seed, the Bears are the No. 2 seed or better either way.
  [exact-5](../issues/exact-5-points-steps.md).
- Which divisions a No. 2 or No. 3 seed's numbers are counted against is
  the search's choice. It works out every choice and shows the one with the
  smallest magic number; where it ran out of time on another, that one
  could be smaller. The build counts these numbers.
- An open goal the search gave up on has no finish to show and is counted
  as such ("ran out of time" in the decision).

## How low a number is

A proof shows that a number is enough. Why it isn't lower is a second
question, and [`tight.rs`](src/tight.rs) has three answers:

| Answer | Means | Who says so |
| --- | --- | --- |
| Tight | A finish reaches one fewer and the team isn't In | The checker plays it (`check::tight`) |
| Says the same | One fewer covers the same finishes, because the team's own results or another rival's number already ask for as much. The number stays where records put it, so the page keeps naming a rival that is still in the race | The search, held against random finishes in the tests |
| Not known | The search ran out of time, or stopped at a tie it can't settle | Nobody, and the build counts it |

Most of what is not known is a No. 2 or No. 3 seed two or three weeks out
([exact-12](../issues/exact-12-settle-more-games-in-time.md)).

When one fewer is enough and says more, the number goes lower. So a rival
that can't win the division in any finish has no number, as the Saints had
none for the Panthers before the last week of 2014. How many numbers get
each answer, by week, is in
[decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md#numbers-that-go-no-lower-exact-4-and-exact-11-2027-01-01).

## What a magic number is here

Games in the season + 1, minus the team's wins, minus the rival's losses. The
1 rules out finishing level. It is dropped once every tie with that rival goes
the team's way; while one could still be lost, the rival is taken to win it.
So one win over the rival can take off 3 (`ways::one_win_takes_off` proves
when), and a tied game takes off half for each side, which is why the code
counts in half wins. Seeds 1 to 4 need every rival's number at zero; a wild
card needs one of them. A test holds every number to the formula or one less.
The page's words for it are in the
[user guide](../docs/user/rooting-guide.md#how-a-magic-number-is-worked-out).

## How likely a game is to go either way

[`curve.rs`](src/curve.rs) gives the home team's chance from the two records
and who is at home, with no betting lines and no ratings. Its numbers are
[a yearly file](../data/yearly-curve/curve.toml) fitted to the last 25
finished seasons ([decision 0027](../docs/decisions/0027-a-pick-is-proven-from-stated-axioms.md),
point 3) and fixed until the next one
([runbook](../docs/runbooks/yearly-curve.md)). The proofs below read it.

| Curve | Fitted to | Reads |
| --- | --- | --- |
| `late_chance` | Week 10 on | The gap between the two win percentages |
| `season_chance` | Every week | The same gap, with last season's record, pulled toward even, counted as 10 games |

## Which side gives the better chance of a title

When a game can help or hurt depending on the others, [`side`](src/side/mod.rs)
adds it all up: what each seed is worth on the road to the Super Bowl, times
how likely each finish is on the curve. A side is proven when that total stays
above zero over the whole range of home rates
([decision 0027](../docs/decisions/0027-a-pick-is-proven-from-stated-axioms.md),
[the proof](../docs/user/how-we-pick-proof.md)). No game
still to play is taken to end in a tie, only a win or a loss (Jim, 2026-12-28).
That is an assumption, and it holds for these sides alone: the clinching
answers above still count ties
([to-do](../issues/ties-in-the-clinching-answers.md)). Games that have already
ended in a tie count here as they do in the standings. The answer is one of:

| Answer | Means |
| --- | --- |
| Right in every finish | The side's win never gives the worse seed, and in some finish a better one. No chance of any game is needed |
| Right on the curve | The total is above zero in each of the seven columns of theorem 4 |
| Can't matter | The seed is the same whoever wins, in every finish |
| Not proven | The axioms don't settle a side |
| Ran out of time | The search stopped before it knew |

It works like the rest of the crate. [`search`](src/side/search.rs) picks the
order of the games and isn't trusted. Its proof is a list of steps
([`check.rs`](src/side/check.rs)): go through the results of a game, or end
the branch, on records alone, because the game can't change the seed any more
(Theorem A), or by adding up strength of victory and of schedule together
([`level.rs`](src/side/level.rs)). The checker walks the list and adds
everything up again in whole numbers, rounded against the side at each step
([`sum.rs`](src/side/sum.rs)). A branch that ends early counts against the
side, so running out of time can lose a side and never make a wrong one.
Trusted here: `check`, `level`, `position`, `spread`, `sum`, `total`,
`worth`, `merge` and `odds`, and what they take from `core`, `rules` and `margin`.

When the tree runs out of time, the same sum is added up another way
([`merge.rs`](src/side/merge.rs)). The games are gone through in one fixed
order, and two ways to the same game that can't be told apart by anything that
still counts are one position, added up once. What still counts is written
out for each position: the records of the teams that can still finish level
with ours, their wins over each other and over the opponents they share, and,
only for teams that can still tie all the way to strength of victory, what
that strength is made of. Positions are matched by a 128-bit hash of that
list. The ends that come down to strength are added up exactly, likeliest
first. An end not reached yet counts against the side: with its ties left
open, or, where the game can only turn those ties around, with the chance
that it does (theorem 5 of the proof, `level::turned`). That chance is exact
for each pair of level teams, from the spread of their margin over the games
left ([`spread.rs`](src/side/spread.rs)). So this too can lose a side and
never make a wrong one. Its proof is
one step, the work allowed, and the checker adds the whole sum up again. That
the list holds everything that counts is trusted, and tested: on every finish
of small seasons, and against the tree wherever both finish.

It works in any week. The caller says how much work a search may take, and a
question that needs more ends as "ran out of time": early in a season that is
every game, near the end hardly any. Each search leaves out branches less
likely than some chance, and the next one goes further, down to leaving out
nothing. When a search has left out more than half of all chance the next one
isn't tried, so a question far from an answer is given up in a moment. With 32
games left that settled every game for all 32 teams in the trials on 2018,
2020, 2023 and 2024, in 0.2 to 4 seconds a season on four cores with a limit of
a million, and 1,887 of the 1,920 games had a proven side or can't matter. 2021
took 17 seconds with a limit of 20 million. With 48 games left and a limit of
three million, every game was settled in 2024 (18 seconds), all but 1 of 480 in
2018 (5 minutes) and all but 27 in 2020 (10 minutes); of half the games, 198 of
240 in 2023 and 183 of 240 in 2021 (9 and 12 minutes). The tree alone settled
105 and 115 of those at a million. With 64 games left, 2024, about half were
settled at a million. Before week 1 every question is given up, in 2 seconds
for all 480: the merged sum isn't tried when the teams that can finish level
with ours have more than 64 games left, since it never fits. The limit is the only thing in the way there: with 40 million, of a
sixth of the games, all 80 were settled in 2023 (3 minutes) and 78 of 80 in
2021 (8 minutes), and with 64 games left 36 of 40 in 2024 (4 minutes). All the
work is in the ends that come down to strength of victory. No week number
decides anything. A curve
file for another season proves nothing.

Nothing on the site or in the guide file reads it yet. It was checked against
brute force: 7,778 answers in the last weeks of 23 seasons (2002 to 2025
without 2022), cut to six games left, agree with every finish played out. With the merged sum the same holds for 19,585 answers, down to nine games left, and both ways agree on all 3,119 answers that both finish in seven weeks of five seasons. A smaller set of these runs with the tests.

## Who can meet in the playoffs

[`meet.rs`](src/meet.rs) says whether two teams can still meet, in which
round and on which seeds
([BEAR-027](../docs/requirements.md#bear-027-who-a-team-can-still-meet-in-the-playoffs)).
The regular season sets the seeds, and the seeds set who can meet where, so
a scenario is a pair of seeds with one whole finish that ends on them.

| Part | Trusted | Does |
| --- | --- | --- |
| `meetings` | Yes | Goes through every way a bracket of six or seven seeds can go, and lists the rounds two seeds can meet in with the wild card games that have to go one way |
| `check` | Yes | Plays a scenario's finish through the standings code: both teams end on exactly its seeds, with no tie left to a coin toss |
| `Table::search` | No | Finds the finishes. With 17 games left or fewer it plays every finish without a tie game. With more it tries 150,000, a third by coin and the rest with a strength for every team, then aims at pairs of seeds each team can end on alone that no finish has shown together |
| `tidied` | No | Turns every game the two don't play in to a win for the better record so far, wherever the finish still passes `check`, so the results left are ones that finish needs |

"Can't happen" is said only with a proof: a team is out of the playoffs
(`verify::state`), no pair of seeds the two can still end on leads to the
round (`verify::possible_seeds`), or every finish without a tie game was
played. Anything else is "not known". A test holds a search of some finishes
to every finish of a last week: what it shows is there, and what it rules
out is in none. No game left is taken to end in a tie, as for the sides
below. On the standings of 2026-12-28, 33 games left, a build spends about
two seconds and leaves 8 of 1,952 rounds not known.

## Every way to clinch

[`ways.rs`](src/ways.rs) lists every smallest set of results that clinches
a goal, over all the games left. It takes a finish in which the team misses,
and since any set that clinches has to rule that finish out, it tries another
result for each of the finish's games until no such finish is left. Each set
then gets a certificate like any other fact, and one refusal drops the whole
list, since it would no longer be complete. That none is missing is tested,
not proven: in random finishes without ties a team reaches its goal just when
one of its ways happened. Sets that only a tie game makes are left out, and
those after which strength of victory can still go either way are listed
apart, unproven. For those, [`strength_range.rs`](src/strength_range.rs)
gives the lowest and highest each team can end on with the list's results in
and the two level: exact, by adding up each game's best and worst. The two
ranges don't say who wins the tie, since one game can move both.

[`level.rs`](src/level.rs) says whether the two can end exactly level, so
that strength of schedule decides. Overlapping ranges or a likelihood are
never enough: it adds up which sums the last games can still reach, builds a
finish that ends on zero, and the standings code has to go past strength of
victory in it. With as many wins each, the two are level just when the teams
one beat win a fixed number more of the other games than the teams the
other beat, which is the whole set of such finishes in one line. Who then
wins on strength of schedule is named only with a proof: a multiple of the
strength of victory margin, zero in those finishes, is added to the
schedule margin, and the exact range of that sum stays on one side of zero.

The row's one line (`cli/src/clinch/brief.rs`) says "Lions lose 2" only when
any two of their losses will do: every combination it stands for has to hold
one of the proven lists.

## Getting Started

```sh
cd bear_down
cargo test -p bear_down_clinch
```

The tests play real seasons early, mid and late (week 1, with everyone
0-0, through week 18), check that every certificate verifies and that
every proven fact holds in random finishes, and break real certificates on
purpose: a branch removed, a split replaced by "records decide it", the
opposite claim, another team's proof, an own-game step in a claim about
one seed, a margin leaf where the margin can go either way.

## Proofs of the checker

[`src/verification.rs`](src/verification.rs) holds Kani proofs
([formal verification standard](../../standards/docs/formal-verification.md))
that the bounds a records leaf adds up really bound every finish, that
nothing overflows, that a tree with a missing branch is refused, and that
the range of a strength margin is exact. Two more are about one step of the
sum behind a side: it is never above the truth, and it never overflows:

```sh
cd bear_down
cargo kani -p bear_down_clinch --harness bounds_hold_in_every_finish
```

Run one harness at a time on a small machine.

## What a build reports

The site build and the odds computation print one line when they work out
clinching answers, and one more for each fact that was dropped:

```text
bear_down: clinch: 365 facts verified (105741 steps, 33263 splits, biggest 34581), 173 finishes verified, 0 open without a finish, 0 dropped
```

A second line counts the sides, and a game that ran out of time is in it:

```text
bear_down: clinch: 13 sides proven (10 right in every finish, 3 on the curve), 47 games can't matter, 0 not proven, 0 ran out of time
```

## The early weeks

[`swing`](src/swing/mod.rs) works out what each game of a week does to every
team's seeds in any week, by divide and conquer
([the plan](../docs/plans/2026-12-picks-from-week-one.md)). **It is an
estimate, not a proof**: a tie that gets past conference record counts as a
coin toss, until
[the exact tables](../issues/provable-7-exact-tables-from-week-1.md) are in. No
side rests on it.
`cargo run --release -p bear_down_cli -- swings --week 1` prints it, with what it rests on first.

[`swing::rows`](src/swing/rivals.rs) reads the same tables by rival and not
by game: a row for each rival of a team, which is what the rival's wins from
here on cost the team at each line between two seeds
([the plan](../docs/plans/2026-12-biggest-threats.md)). A game's swing is
split by which of its two teams ends next to ours, and a rival's row is the
sum of its parts. The same estimate. The Threats place shows it, as an
estimate (BEAR-030), and no side rests on it.
`cargo run --release -p bear_down_cli -- threats --team CHI --week 1` prints
the rows, the biggest first.
