# Plan: proven picks from week 1

- Status: step 1 is built (2026-12-27), step 2 is next
- Asked for by Jim, 2026-12-27: "I think our algorithm is not good enough if
  we can't do week one. That is the fun of the app that we have picks for the
  whole season." And: "I truly believe this can be handled in O(n) time with
  linear programming or divide and conquer algorithms."
- Extends: [decision 0027](../decisions/0027-a-pick-is-proven-from-stated-axioms.md),
  whose trial stopped three weeks before the end
- To-do: [the real tiebreakers](../../issues/early-weeks-real-tiebreakers.md)

## Summary

Nothing about week 1 makes it impossible. Decision 0027's axioms give every
game left a chance, so what a result is worth to a team is one definite
number in any week. The old method walks through finishes, and with 272 games
left there are too many.

A trial of a divide and conquer method works out that number for all 32 teams
and every game of week 1 of 2026 in about 3 minutes on four cores, with no
random numbers. **It is not a proof yet.** It counts a tie that gets past
head to head, division record and conference record as a coin toss, and it
compares a team with each rival one at a time. The real rules do neither.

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
| Weeks 10 on (0027's curve: -1,981.2) | -1,981.0 | -1,977.1 |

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

## Steps

1. **Built.** The trial's method is [`swing`](../../clinch/src/swing/mod.rs)
   in `bear_down/clinch`, starting from last season's record. Its output says
   it rests on the coin toss, and it refuses week 15 and later.
   `bear_down swings --week 1` prints it. [What the build
   found](#what-the-build-found) is below.
2. [The real tiebreakers](../../issues/early-weeks-real-tiebreakers.md): carry
   both results of the game together, with the real rules for ties of three or
   more, then common games, then the limit for strength of victory. It must
   agree with 0027's tree wherever both give an answer.
3. Change decision 0027 and the fans' pages with what step 2 reaches, and take
   the wording to Jim. Until then no page calls an early side proven.

Weeks 15 and 16 have no safe method before step 2. In 2023 and 2024, 96 to 187
of the 256 to 320 conference sides there would hold in the same estimate, with
common games worked out.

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

Step 2 will take longer to run, by a rough guess 15 minutes a week for all
teams. That is measured before it is turned on.

## Downsides

- About a quarter of a team's conference games in week 1 are too small to
  matter, and more won't be proven.
- A team that changed a lot since last season starts in the wrong place.
- The trial left out ties in games still to play.
