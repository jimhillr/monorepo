# Plan: proven picks from week 1

- Status: steps 1 and 2 are built. Step 3 is next. Rewritten 2026-12-28
- Asked for by Jim, 2026-12-27: "I think our algorithm is not good enough if
  we can't do week one. That is the fun of the app that we have picks for the
  whole season." And: "I truly believe this can be handled in O(n) time with
  linear programming or divide and conquer algorithms."
- Extends: [decision 0027](../decisions/0027-a-pick-is-proven-from-stated-axioms.md)
- To-dos: [merge positions that are alike](../../issues/provable-8-merge-alike-positions.md),
  [the limit on strength of victory](../../issues/provable-6-limit-on-strength-of-victory.md),
  then [exact tables with common games](../../issues/provable-7-exact-tables-from-week-1.md)

## Summary

There is one method, the same in every week, and it plays nothing out at
random. It proves a side or says it has no proof. What changes over a season is
how many games it gets through. **The current week comes first, then back toward
week 1.** Jim, 2026-12-28:

- "We should have one algorithm that works for the whole year from week 1 to
  the final week with a mechanism to ensure it has good results the whole
  time." And: "having specific cutoffs seem like a bad pattern."
- "the goal would be a fully provable algorithm with zero simulation. Only add
  as much simulation is needed to keep runtime under a certain time limit. I
  firmly believe simulation is not necessary and a mathematical proof is
  possible."
- "let's just go as far as we can without simulation. As long as the current
  week have fully proven picks then I'm happy. We can improve the algorithm
  more and more to try and get more future week's".

Two parts work toward each other:

- **From the end of the season back**, the exact tree of 0027
  (`clinch/src/side/`). It uses the full tiebreakers and has proven nearly every
  game of the last two weeks. The counts are in
  [0027, point 10](../decisions/0027-a-pick-is-proven-from-stated-axioms.md#10-the-same-method-in-every-week).
- **From week 1 forward**, tables that divide and conquer, below
  (`clinch/src/swing/`). They work in any week, but aren't a proof yet: a tie
  that gets past head to head, division record and conference record counts as a
  coin toss, and a team is compared with each rival one at a time. Nothing calls
  their sides proven, and no side rests on them.

## Why stopping early isn't enough

Jim, 2026-12-28: once a team is out, "that scenario can stop so more than half of
the search space is nullifies". The tree does that, and it is a big help late in
the season. Early on, what is left is still far too much. Sampled on 2024, the
branches for one game:

| Before week | With the stop | Without |
| --- | --- | --- |
| 18 | 1 | 2^8 |
| 17 | 2^5 | 2^17 |
| 16 | 2^11 | 2^26 |
| 13 | 2^34 | 2^55 |
| 9 | 2^74 | 2^92 |
| 1 | 2^157 | 2^175 |

So the early weeks need the tables, which add up many finishes at once.

## A few numbers for each team, not every path

Jim, 2026-12-28: "I do feel like this problem can be simplified somehow by
defining every state via the magic number or some similar construct, so rather
than tracking every possible traversal of a tree, we are tracking some single
metric for each team week over week."

It works, with a few numbers for each team in place of one.

**What one number loses.** Say A and B are level with three games left: A
against B, A against X, and B against Y. If A beats B, A loses to X and B beats
Y, they end level, and A won the game between them. If B beats A, A beats X and
B loses to Y, they end level on the same number of wins, but now B won it. The
number is the same and the seed isn't.

**What is enough.** Go through the games left one at a time and keep, for each
rival, its distance from our team. Once it can't end level with us, only "ahead"
or "behind" matters, and all such teams of a division are one count. Only a
rival that can still end level keeps more: its division, conference and common
game records, and who beat whom. Two paths that agree on all of that are one
from there on.

A trial, with no ties to come and every tie that gets to strength of victory
counted against the side, on games with a team of the conference in them:

| Before week | One number settles | A few numbers settle | If an open tie also came out the same after both results | Computer time, one core |
| --- | --- | --- | --- | --- |
| 17 (2024) | 96 of 256 | 224 | 253 | under 1 s |
| 16 (2024) | 72 of 256 | 208 | 248 | 9 s |
| 16 (2025) | 94 of 288 | 224 | 271 | 11 s |
| 16 (2023, 28 teams) | 30 of 280 | 102 | 226 | 5.5 minutes |
| 15 (2024, 28 teams) | 70 of 280 | 133 | 251 | 7 minutes |

These count what a proof could reach. They aren't proofs. For one game of the
2024 Steelers the most positions kept at once grows from 506 before week 16 to
7,000 before week 15, 32,000 before week 14 and 430,000 before week 13. So this
reaches back four or five weeks, and the tables below are for the weeks before.

## The method

The league's shape does the work. In a conference, each division plays all
16 games of one other division, and each team plays one team in each of the
two others: the one that finished in the same place last season.

1. **Division.** For each way its teams can do outside the division, a table
   has the chances of who wins it and who else is at or above a given record.
   It covers all 729 ways the six pairs of teams can split their games.
2. **Pair of divisions.** Their 16 games are summed by how many each team
   won, so two tables make one.
3. **Conference.** The 16 same-place games form four separate loops of four
   teams, so they join the two pairs one loop at a time.
4. **One game's swing.** The chances are straight lines in each game's
   chance. So putting "home win less away win" in place of that one game, in
   the one table it belongs to, gives its swing exactly.

**On O(n).** Once the tables are built, each game to judge costs about the
same, so the work grows with the number of games. That rests on the NFL's
fixed shape; the tables grow very fast with the size of a division. Linear
programming can settle whether a finish is possible, but not how likely it is,
so it isn't used.

## What week 1 starts from

A record of 0-0 says nothing, so week 1 needs its own axiom. Both candidates
use results only: no Elo and no betting lines.

> Every team starts from last season's record, pulled more than halfway back
> to even, and this season's games take over as they are played.

As a formula, with one curve for the whole season:

- `rating = (wins + 10 x (0.5 + 0.4 x (last season - 0.5))) / (games + 10)`
- `chance = 1 / (1 + e^-(0.285 + 4.126 x (home rating - away rating)))`

It is fitted to 6,391 games, 2001 to 2025, without ties and neutral sites. The
standard errors are 0.027 and 0.180. The 10 and the 0.4 were the best of a
coarse grid, on the same games. Tested on 2011 to 2025, each season on a curve
fitted only to the seasons before it, they score -2,458.7 in log-likelihood.
The best pair in a finer grid (10 and 0.5) scores -2,458.2, no real
difference, and all teams equal scores -2,498.2.

| Fit, in log-likelihood (higher is better) | All teams equal at the start | Last season's record |
| --- | --- | --- |
| Week 1 | -269.7 | -257.3 |
| Weeks 1 to 4 | -1,042.0 | -1,004.6 |
| Weeks 10 on | -1,981.0 | -1,977.1 |

(Each cell has its own best fit. About 2 is what chance alone would give.)
Since 2001 the team with the better record last season won 61% of week 1
games (218 of 359).

In week 1 of 2026 the choice changes 43 of the 288 conference sides, 2 of them
where both versions put the game at 0.02 points of title chance or more.
**Jim chose last season's record, toned down, on 2026-12-27.** It is in
[the yearly file](../../data/yearly-curve/curve.toml) and in
[decision 0027](../decisions/0027-a-pick-is-proven-from-stated-axioms.md), point 3.

## What the trial gives in week 1 of 2026

A team-game is one game seen by one team. There are 512.

| Team-games | Count | Trial |
| --- | --- | --- |
| A team's own game | 32 | Root for your team |
| With a team of its conference | 288 | 209 move the title chance by 0.02 points or more |
| Between two teams of the other conference | 192 | No side; about 0.001 points or less |

- **It is what it says.** A random simulation with the same short rules agrees
  on all 320 (the differences are what its noise predicts).
- **Home field.** All 209 keep their side over the whole home range of 0027.
- **The curve.** With both its numbers two standard errors higher, or lower,
  one tiny side changes each time and none of 0.01 points or more.

## Where the coin toss fails

Judged by a simulation with the full tiebreakers, for 2023 and 2024, counting
only sides clear of its noise:

| Before week | Sides of 0.02 points or more | Wrong |
| --- | --- | --- |
| 4, 8, 11, 13 and 14 | 1,344 | 0 |
| 15 | 219 | 1 |
| 16 | 174 | 7 |

Against 0027's tree in the last two weeks (2024 both, 2023 the last but one),
7 of 150 sides differ. So the tree keeps the last two weeks, and the coin toss
must never be used from week 15 on.

## Without the coin toss

Take the worst case instead: whoever would hurt the pick wins every tie that
isn't worked out. How many of the 288 conference sides in week 1 still hold
depends on what is worked out, and on whether the same tie between the same
teams has to come out the same after both results of the game.

| Worked out | The same tie | Sides that hold |
| --- | --- | --- |
| Up to conference record | May differ | 0 |
| Up to conference record | Comes out the same | 141 |
| Common games too | Comes out the same | 209 |

**These are estimates** from 160,000 random seasons, counting only sides clear
of the noise. They say what a proof could reach and prove nothing. No side
that holds goes against the trial. (That 209 comes up again is a coincidence:
190 of these are among the 209 above.) All 32 own games hold in every row.

"Comes out the same" is true for common games. It isn't quite true for
strength of victory, which this game itself can move. That needs a proven
limit on how often it happens. If it costs 0.01 points a game, 118 and 188
sides are left in place of 141 and 209.

How far a proof with all of that reaches was sampled again on 2026-12-28, for
the conference games of a week counted for each of their conference's 16 teams.
It takes one side to have a proof when it holds with the full tiebreakers and at
most 1 in 5 strength of victory ties turn around with the game. **That 1 in 5 is
a guess until step 4 proves a limit.**

| Before week | Could be proven |
| --- | --- |
| 1 (2026) | 200 of 288 |
| 5 (2024) | 227 of 260 |
| 9 (2024) | 198 of 258 |
| 13 (2024) | 220 of 320 |
| 15 (2024) | 116 of 320 |
| 16 (2024) | 95 of 256 |

A first version that follows one tie of two teams, with common games, and takes
the worst case for anything messier reaches 138 of 288 in week 1 and 176 of 258
in week 9. Without common games it is under 25. And the tables of the two teams
that play have to be followed together: one team at a time drops 138 to 81.

## Steps

1. **Built.** The tables of [`swing`](../../clinch/src/swing/mod.rs), starting
   from last season's record. `bear_down swings --week 1` prints them, with
   what they rest on first. [What the build found](#what-the-build-found) is
   below.
2. **Built.** The exact tree in every week, one curve for the whole season, and
   its answers in the guide file (`proven`).
3. [Merge positions that are alike](../../issues/provable-8-merge-alike-positions.md),
   as above, in the exact tree.
4. [A proven limit on strength of victory](../../issues/provable-6-limit-on-strength-of-victory.md):
   how often this game itself turns that tie around, from the number of games
   left. The tree uses it to settle games without adding up every sum, and the
   tables can't be a proof without it.
5. [Exact tables with common games](../../issues/provable-7-exact-tables-from-week-1.md):
   both results of the game carried together, with the real rules. They must
   agree with the tree wherever both give an answer.

Each step says how many of a team's games it settles, by week, before and after.

## What the build found

- **It adds up.** In three made-up seasons with eight games left, every seed
  of every team and every swing agrees with a plain listing of all 256
  finishes to 12 decimals.
- **Week 1 of 2026 has 210 sides of 0.02 points or more, not 209.** The trial
  gave the Rams a home edge against the 49ers at a neutral site. Leaving it
  out, as the curve says to, moves three small sides across the line. No side
  turned around.
- **A game that already ended tied counts as a coin toss too**, as in the
  trial: half the time each team won it. 2026 has one before week 15, Giants at Commanders in
  week 5. Step 2 has to count it as the half win it is.
- **Time and memory**, all 32 teams on four cores: 3 minutes 5
  seconds before week 1 of 2026, 28 seconds before week 6, 12 before week 10
  and 5 before week 14. Week 1 takes 2.5 GB of memory.

## Cost at scale

It runs with the odds after each final, and the work doesn't grow with fans.

| Scale | Extra money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0 | Computation time: 3 minutes in week 1, under 1 from week 10, on four cores | Two large pull requests, one for each to-do |
| 5x | $0 | The same | None |
| 100x | $0 | The same | None |

Step 5 will take longer to run than the tables do now. The plan is at most 10
minutes a week for all teams, measured before it is turned on.

## Downsides

- About a quarter of a team's conference games in week 1 are too small to
  matter, and more won't be proven.
- A team that changed a lot since last season starts in the wrong place.
- Until steps 3 to 5 are done, most games before week 16 have no proof, and
  say so.
