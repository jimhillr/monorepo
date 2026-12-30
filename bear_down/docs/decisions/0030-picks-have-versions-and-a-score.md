# 0030. The picks have versions, scored by how many games they prove

- Status: Proposed. Jim chose the score on 2026-12-28; he has yet to approve
  the pull request that adds this
- Date: 2026-12-28
- Builds on: [0027](0027-a-pick-is-proven-from-stated-axioms.md) and
  [0028](0028-only-what-can-be-checked.md)

## Context

Jim, 2026-12-28: "We should start versioning our algorithm so we can revert
if a newer one is worse. We also likely need to decide and scoring method for
how good the algorithm is."

The estimated picks have had a dated version since December 5
(`MODEL_VERSION`), and a score of their win chances
([model scorecard](../model-scorecard.md)). The proven picks had neither.

## Decision

### 1. Two numbers

| Version | What it is |
| --- | --- |
| 1 | The estimated picks, on the site today |
| 2.0 | The first proven picks (0027), as they landed on 2026-12-28. No page used them |
| 3.0 | The same with one rule changed: a game still to play never ends tied (Jim, 2026-12-28) |
| 3.1 | The rules of 3.0. Where the tree is too much work, equal positions are added up once |
| 4.0 | One win chance curve all season and the home range that goes with it (0027, point 3, 2026-12-28). Otherwise 3.1 |
| 4.1 | The rules of 4.0, with one more lemma: where a game can only turn a tie on strength of victory around, the chance that it does (theorem 5 of [the proof](../user/how-we-pick-proof.md#when-a-game-can-only-turn-a-tie-around)). Jim said yes on 2026-12-29 |

The first number changes when a rule of what counts as proven changes, and
that needs Jim's yes. The curve is one of the rules, so its yearly refit is a
new first number too. The second changes when the same rules settle more
games. The version in use is one line, `PROVEN` in
[`clinch/src/version.rs`](../../clinch/src/version.rs).

### 2. The score

**The share of games with a proven answer.** Jim chose this over how often a
pick turned out to help.

- **A question** is one team and one game it doesn't play in, in the week
  about to be played.
- **An answer** is a side, or that the game can't change the team's seed.
- **Not an answer:** "not proven" (the rules don't settle a side) and "out of
  time" (the search stopped). They are counted apart, because only the
  second gets better with a faster search.
- **What is asked:** every week of the last five finished seasons without
  2022, for all 32 teams: 40,320 questions. 2022 has a game that was never
  played, so wins don't rank its teams.

A pick is who a fan should want to win, so whether that team won says nothing
about the pick, and it isn't counted.

### 3. When a new version replaces the old one

All of these, and `clinch-truth compare` checks them:

1. **No wrong answer.** One fails the version, whatever it scores.
2. **No opposite answers.** Under the same rules, two versions that prove
   different things about a game can't both be right.
3. **At least as many answers**, to the same questions.

The run time is written down with each score and isn't a rule yet. A search
may do 250,000 pieces of work (`most_work`). A higher limit settles more
games and is a new version too.

### 4. What counts as wrong

The checker of 0027 already refuses a proof that doesn't add up. The score
asks again, with seeds from the standings code alone:

- **Every week:** the season as it really ended, with this one game turned
  around. An answer said to hold in every finish must hold in that one.
- **Each last week:** all 65,536 finishes without a tie. A side that rests on
  the win chances is added up in full, at every home rate 0027 uses, and must
  come out ahead by at least the swing it claims.

So a side that rests on the win chances is checked in full only in the last
week. Before that the checker of 0027 stands alone.

### 5. Changed answers need a new version

A test on every pull request asks four past weeks again. It fails when an
answer differs from the committed one, so the picks can't change without a
new version and its score. The steps, and how to go back, are in
[`data/pick-versions`](../../data/pick-versions/README.md).

## The first scores

**Version 4.0 proves 18.0% (7,267 of 40,320).** 3.1 proved 7,260, 3.0 6,979
(17.3%) and 2.0 6,071 (15.1%). None has a wrong answer, and each may replace
the one before.

| Before | 2.0 | 3.0 | 3.1 | 4.0 | 4.0's sides | Can't matter | Not proven | Out of time |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| The last week | 99.4% | 99.9% | 99.9% | 99.9% | 175 | 2,223 | 2 | 0 |
| The last two weeks | 87.5% | 98.1% | 98.1% | 98.2% | 715 | 1,643 | 42 | 0 |
| The last three | 39.8% | 58.7% | 67.5% | 67.6% | 624 | 999 | 89 | 688 |
| The last four | 17.6% | 22.2% | 24.9% | 24.9% | 146 | 452 | 3 | 1,799 |
| The last five | 8.4% | 11.4% | 11.5% | 11.5% | 34 | 212 | 0 | 1,884 |
| The last six | 1.3% | 1.9% | 2.0% | 2.0% | 7 | 37 | 1 | 2,205 |
| Any week earlier | 0% | 0% | 0% | 0% | 0 | 0 | 0 | All |

| Version | Gained on the one before | Lost | Changed |
| --- | --- | --- | --- |
| 3.0 | 909 | 1 | 0 |
| 3.1 | 281 | 0 | 0 |
| 4.0 | 7 | 0 | 0 |

4.0's slowest week took 113 seconds on 4 cores, 3.0's took 62.

**Version 4.1 proves 18.1% (7,296 of 40,320)**: 29 more than 4.0, none lost,
none changed, none wrong. All 29 are three or four weeks from the end of a
season: 68.6% of the answers three weeks out where 4.0 has 67.6%, and 25.1%
four weeks out where 4.0 has 24.9%. Its slowest week took 153 seconds on the
machine where 4.0's takes 138. Why a proven limit adds so little is in
[the plan](../plans/2026-12-picks-from-week-one.md#what-the-limit-on-strength-of-victory-gives).

The guide file is built with a shortcut the score doesn't take: when a quick
try and one full search settle none of a team's games, it stops there. So a
guide can have fewer answers than its version's score, never different ones.

The number is low because every week of a season counts the same and most have
no proof yet. That is the point: it rises as the proofs work back to week 1,
which is the goal Jim set.

2.0's score may be a little low before the last six weeks. To save an hour,
its run asked one question a team first and counted the rest of the week as
out of time when none had an answer. Runs since then ask everything.

## Alternatives

- **How often a pick helped**: turn one game of a finished season around and
  see whether our side gave the team the better seed. It can compare any
  picks, version 1 included, and counts games by what they were worth. In a
  trial on six seasons both kinds helped far more often than they hurt. Jim
  chose the simpler number. Version 1
  therefore has no score here.
- **Weigh games by how much they matter.** What an unproven game is worth
  isn't known without an estimate, and 0028 rules those out.
- **Win chances against results** (a Brier score). It judges the curve, not
  the picks. Point 3 of 0027 has the tests of the curve.

## Cost at scale

| Scale | Extra money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1,000 MAU) | $0 | CI time, seconds a pull request | A 40 minute run for each new version |
| 5x (5,000 MAU) | $0 | The same: the work doesn't grow with fans | The same |
| 100x (100,000 MAU) | $0 | The same | The same |

## Downsides

- **A looser rule scores higher.** That is why new rules need Jim's yes, and
  why the first number shows them.
- **A better curve doesn't move the score.** It changes answers, not how many
  there are.
- **The seasons scored are among those the curve was fitted to.** That can't
  make an answer wrong under the rules, but the curve isn't tested here.
  [provable-3](../../issues/provable-3-test-on-25-seasons.md) does that.
- **Four in five answers are "can't matter".** The two are listed apart
  so a version can't hide behind them.
