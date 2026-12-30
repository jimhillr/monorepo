# Plan: proven picks from week 1

- Status: steps 1 to 4 are built. Rewritten 2026-12-28. Step 5 was measured
  the same day and split in two
  ([what the tables have to work out](#what-the-tables-have-to-work-out)).
  Step 4 was built on 2026-12-29: its limit is proven and settles few games,
  and the form the tables need is still missing
  ([what the limit on strength of victory gives](#what-the-limit-on-strength-of-victory-gives)).
  [Threats by seed](#threats-by-seed) added 2026-12-29
- Asked for by Jim, 2026-12-27: "I think our algorithm is not good enough if
  we can't do week one. That is the fun of the app that we have picks for the
  whole season." And: "I truly believe this can be handled in O(n) time with
  linear programming or divide and conquer algorithms."
- Extends: [decision 0027](../decisions/0027-a-pick-is-proven-from-stated-axioms.md)
- To-dos: [a limit on strength of victory that the tables can add up](../../issues/provable-11-a-limit-on-strength-the-tables-can-add-up.md),
  then [tables that are a proof](../../issues/provable-7-exact-tables-from-week-1.md)
  and [the rules among rivals in them](../../issues/provable-9-rules-among-rivals-in-the-tables.md).
  Beside them, for the tree:
  [fewer positions while the game is in the race](../../issues/provable-12-fewer-positions-while-the-game-is-in-the-race.md)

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

## A game counts only where a team ends next to ours

Found on 2026-12-28, while working out step 5 for one team. Take our team, a
game it doesn't play in, and one finish of all the other games. Say our team
ends on `w` wins. Call the finish **close** when one of the game's two teams is
in our conference and, this game left out, ends on `w` or on `w - 1` wins.

> In a finish that isn't close, our seed is the same after both results of the
> game, as far as every step before strength of victory goes.

Why. Before strength of victory, our seed needs two things. One is which teams
of the conference end with more wins than ours, which with as many, and which
with fewer. The other is the games of the teams that end level with ours, and
our own. Teams with more wins only count: how many in each division. The game
moves one of its teams up a win and leaves the other where it was. That changes
a team's group only when it stood on `w - 1` or `w` without the game, which is
a close finish. In any other finish neither of its teams is level with ours
after either result, so the game isn't one of a level team's games either.
Nothing the steps read has changed.

What follows from it:

- **The swing is a sum over close finishes only.** What is left outside them is
  strength of victory and of schedule, which step 4 limits. In 40,000 sampled
  seasons with the full tiebreakers it came to 0.03 points of title chance at
  most for a Bears game in 2026, and to under 0.005 before week 1.
- **Both results needn't go through the tables together.** In a close finish,
  take our worst seed after one result and our best after the other. Each is a
  sum for one result, which the tables already know how to add up. This is a
  lower bound for the swing, so it proves a side when it is over zero. Carrying
  the same tie the same way after both results proves a few more games (the
  last two columns below), and costs every table a second copy.
- **A limit on what a game can be worth**: the chance of a close finish times
  the biggest step between seeds. For the Bears before week 1 of 2026 a close
  finish has a chance of 18% to 46%, depending on the game.
- **The tree can stop** at a position that no close finish can follow.

## What the tables have to work out

The bound above was tried on sampled seasons with more and more of the
tiebreakers worked out, and the worst case for the rest. **These are samples,
not proofs.** They say what a proof could reach before it is built. A game
counts when its bound is clear of the noise. Only games with a team of our
conference in them, and not our own.

The Bears in 2026, 40,000 seasons:

| Before week | Games | Really one-sided | Ties of two only | Each rival against us alone | Real rules up to conference record | Every step before strength of victory | The same, and the same tie the same way |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 9 | 7 | 0 | 0 | 4 | 5 | 7 |
| 5 | 8 | 8 | 1 | 1 | 4 | 8 | 8 |
| 9 | 11 | 8 | 2 | 5 | 6 | 6 | 7 |
| 13 | 9 | 9 | 2 | 5 | 6 | 6 | 6 |
| 15 | 10 | 8 | 2 | 3 | 3 | 3 | 3 |
| 16 | 9 | 5 | 2 | 2 | 2 | 3 | 3 |

All 32 teams in 2024, 12,000 seasons:

| Before week | Games | Really one-sided | Each rival against us alone | Real rules up to conference record | Every step before strength of victory | The same, and the same tie the same way |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 320 | 273 | 31 | 80 | 200 | 225 |
| 5 | 260 | 228 | 28 | 101 | 175 | 194 |
| 9 | 258 | 171 | 44 | 106 | 137 | 149 |
| 13 | 320 | 179 | 89 | 141 | 153 | 167 |

The columns:

- **Ties of two only.** A tie of our team with one other is worked out, with
  common games. Anything with three teams or more is left open. This was to be
  the first version of step 5. It proves next to nothing: before week 1 seven
  close finishes in ten have two teams or more level with ours.
- **Each rival against us alone.** Every division's own order is worked out in
  full. A rival of another division is surely ahead of us when its conference
  record is better and it didn't lose to us, surely behind the other way round,
  and open otherwise. The tables can carry this: for each division, how many of
  its teams are surely ahead and how many are open.
- **Real rules up to conference record.** Also the sweeps and the head to head
  among the rivals themselves, in ties of any size. Common games between
  divisions stay open. Knowing only our own head to head, and not the rivals'
  among themselves, loses most of this: 43 of 320 before week 1 of 2024.
- **Every step before strength of victory**, and the same with one tie carried
  the same way after both results.

So three things are true at once:

1. **Ties of three or more can't wait.** The first version has to have them.
2. **Common games between divisions can.** They add less than the rules among
   rivals do, and they are the hardest thing for a table to carry.
3. **What the tables can carry today proves about a tenth of the games before
   week 1, and a quarter before week 13.** For a team well ahead, like the Bears
   from the middle of 2026, it is half.

Why the tables can't carry more as they are: a table sums a division over how
many games each of its teams won elsewhere, and forgets which. A sweep between
a team of one division and two of another needs the games themselves. Each
division would have to keep, for every team level with ours, its place, its
conference record and its order, about 500 cases where there are 5 today, and
the joins grow with the square of that. That needs a new idea, not more
computer time, and it is [its own to-do](../../issues/provable-9-rules-among-rivals-in-the-tables.md).

**None of this is a proof without a limit on strength of victory.** Outside
the close finishes the game still moves it, and the limit has to come in a
form the tables can add up: the chance that a tie gets that far and the game
turns it, together. Step 4 proved two limits. Neither is that form yet
([below](#what-the-limit-on-strength-of-victory-gives)).

## What the limit on strength of victory gives

Built and measured on 2026-12-29. In the method's own terms it is a
**lemma**: theorem 5 of [the proof](../user/how-we-pick-proof.md#when-a-game-can-only-turn-a-tie-around),
from axioms 2 and 5. It adds no axiom and no second kind of pick
([how a change is judged](../../AGENTS.md#changing-how-the-picks-are-made)).

**What is proven.** Take a position where the same teams are level with ours
after both results of the game, none of them plays in it, and all of them
have played their own games. The seed then differs only in a finish where the
game carries a strength margin between two level teams to zero or across.
For one pair, that is the chance that the other games leave the margin in one
known stretch, and the spread of the margin is exact: one pass over the games
left. Added up over the pairs, it is how often the game can turn a tie. An
end that isn't added up counts against the side with that chance times the
gap between its seeds, and no longer with the whole gap.

**How close it is.** For the Bills before week 15 of 2024, the ends that
weren't added up left 0.46 points of title chance open between the two sides
of a game. With the limit they leave 0.005 to 0.02. For the Eagles, 1.2
points became 0.01 to 0.07. That is about 20 to 100 times closer.

**How many games it settles.** Few. It is version 4.1 of the picks, scored as
every version is ([decision 0030](../decisions/0030-picks-have-versions-and-a-score.md)).
It proves 7,296 of the 40,320 answers where 4.0 proves 7,267: 29 more, none
lost, none changed and none wrong. Every one of the 29 is three or four weeks
from the end of its season:

| Before | Sides, 4.0 | Sides, 4.1 | Out of time, 4.0 | Out of time, 4.1 |
| --- | --- | --- | --- | --- |
| Week 15 of 2020 | 183 | 191 | 117 | 109 |
| Week 16 of 2021 | 126 | 137 | 240 | 228 |
| Week 15 of 2023 | 8 | 9 | 442 | 441 |
| Week 16 of 2023 | 107 | 111 | 260 | 256 |
| Week 15 of 2024 | 71 | 74 | 288 | 285 |
| Week 15 of 2025 | 40 | 41 | 275 | 274 |
| Week 16 of 2025 | 91 | 92 | 71 | 70 |

(One more game of week 16 of 2021 went from out of time to "neither side is
proven".) Every other week of the five seasons is the same, weeks 14 and 17
to 18 among them: the last two weeks were settled already, and five weeks out
nothing gets as far as an end. It costs about a tenth more time: the slowest
week takes 153 seconds on four cores where 4.0 takes 138 on the same machine.

**Why so few.** Before week 15 of 2024, 298 questions went on to the merged
sum.

- **250 have too many positions.** They stop long before any position has
  all its level teams' games played, so no limit at the ends reaches them.
- **48 are added up and stay open.** In most of them the game moves nothing
  but strength of victory. The limit shows how small the swing is, a few
  hundredths of a point or less, and not which side it is on. A side that small is
  still a side (Jim, 2026-12-28), and only adding up every end finds it.
  The limit settles 3 of the 48.

### The limit in a form that stops the sum early

The first limit needs every level team to have finished. To stop earlier we
proved a second one, for any position the game is **apart** from: neither of
its teams can still end level with ours.

> At a position the game is apart from, the chance that it changes our seed
> is at most the sum, over the pairs of teams that can still end level with
> ours (ours among them), of two chances multiplied: that both end level with
> ours, and that the game turns their tie.

Why. By [the lemma above](#a-game-counts-only-where-a-team-ends-next-to-ours),
below such a position every step before strength of victory reads the same
after both results. So the seed changes only when two teams level with ours
are compared on strength and the game carries their margin to zero or
across. Whether the two end level with ours hangs on their games and ours
alone. With as many wins each, their margin is their wins times a sum with
one number for each other team: one's wins over it less the other's, times
that team's wins. A game between two teams that have no game left against
either adds a known step to that sum, with its own chance, whatever the pair
and our team do. And adding more games to a sum never makes any stretch of it
more likely than the most likely stretch of that width was before. So the
second chance is at most the biggest chance any stretch that wide has in the
spread of those games alone. The two chances are of separate games, so they
multiply.

It is the joint form step 5 asks for, and **it is far too loose to use**:

- **At the first position.** For the Steelers before week 15 of 2024, in the
  9 games the limit applies to from the start, it leaves 2.8 to 16 points of
  title chance open. The limit at the ends says the truth is 0.01 points or
  less.
- **Stopping early.** Stopping at every position the game is apart from
  leaves 0.6 to 1.4 points open in the Steelers' games with a team still in
  the race. Stopping only where it leaves under 0.1 of a point almost never
  applies (1 position in 100), and working it out costs more than it saves.
  At the work a search may do, it settles no game more.
- **Before week 1 it says nothing.** No team has finished its games against
  anyone, so the spread it may use is empty and the chance is 1.

Where it loses. It counts every pair that can end level, whether or not their
tie gets as far as strength of victory. It takes the whole gap between the
best and the worst seed, where one turned tie moves a seed or two. And it
takes the most likely stretch, where the margin is seldom near zero. The
truth is small for all three reasons at once, and a sum over pairs gives each
away.

**The most any such limit could add.** With a limit of nothing at every
position the game is apart from, which is not a proof, the sides proven went
from 74 to 97 before week 15 of 2024, from 14 to 24 before week 14, and from
110 to 135 before week 16 of 2023. So a good joint limit is worth about 20
sides a week in those weeks, and no more. The rest of what stops the tree
is the number of positions while a team of the game is still in the race:
in the Steelers' three such games, more than 8 positions in 10.

So, for what comes next:

1. **The tree** gains more from [fewer positions while the game is in the race](../../issues/provable-12-fewer-positions-while-the-game-is-in-the-race.md)
   than from any limit on strength.
2. **The tables** can't take either limit as it is.
   [The limit they can add up](../../issues/provable-11-a-limit-on-strength-the-tables-can-add-up.md)
   has to count only the ties that get to strength, which the tables know,
   and has to work out the spread given whom the two teams beat.

The trial of the second limit is not in the repo: it settled nothing.

## Threats by seed

Jim, 2026-12-29: "Maybe we [put] threats on one axis and seed on the other
axis and then from there evaluate threats similar to how we evaluated if we
should try for number 1 seed or focus on making playoffs with some weighting
system." And, on week 1: "we should not be focused on SoV as a loss for an nfc
threat is clearly the better outcome."

The grid is what the method already adds up. It needs no new axiom, and it
isn't a second kind of pick
([how a change is judged](../../AGENTS.md#changing-how-the-picks-are-made)).

- **Seeds.** The bracket (axiom 1) says what each seed is worth, so it says
  what getting over each line between two seeds is worth. With the home team
  winning 57.1%, in points of title chance: the 1 seed over the 2 seed 8.3,
  then 1.1 and 0.8, the division (4 over 5) 1.5, then 0.4 and 0.3, and the
  playoffs (7 over out) 3.9. The title chance is the sum, over the seven
  lines, of the line's worth times the chance of ending on the good side of
  it. So how the 1 seed weighs against the playoffs is worked out, and no
  weight is ours.
- **Threats.** By [the lemma above](#a-game-counts-only-where-a-team-ends-next-to-ours),
  a game moves our seed only in a close finish: one of its two teams ends
  level with ours or one win short. The chance of that, at a line, is how
  much of a threat the rival is there.
- **The grid.** Rivals down the side and the seven lines across. A game is
  worth what one win does to its own two teams' rows. Everything else it
  does is strength of victory and of schedule, which step 4 limits.

`bear_down swings` prints one row of it for each game: the swing in the
chance of each seed. For the Bears before week 1 of 2026 (the tables as built,
so estimates and not proofs), home win less away win:

| Game | Side | Title chance, points | Where the rival threatens most |
| --- | --- | --- | --- |
| Patriots at Seahawks | Patriots | 0.158 | Seahawks, the 1 seed |
| Saints at Lions | Saints | 0.156 | Lions, the division |
| Falcons at Steelers | Steelers | 0.078 | Falcons, a wild card |
| Buccaneers at Bengals | Bengals | 0.069 | Buccaneers, a wild card |
| Commanders at Eagles | Commanders | 0.053 | Eagles, the 1 seed |
| Cowboys at Giants | Giants | 0.042 | Cowboys, a wild card |
| Cardinals at Chargers | Chargers | 0.021 | Cardinals, a wild card |
| Packers at Vikings | Vikings | 0.018 | Packers, the division |
| 49ers at Rams | Rams | 0.007 | 49ers, the 1 seed |
| The 6 games between two AFC teams | None | 0.001 or less | Strength of victory and schedule only |

So three rules of thumb Jim gave on 2026-12-29 come out as results, not as
rules. The AFC team against an NFC team: 4 of 4. Against the bigger threat
when two NFC teams play: 5 of 5. And the games that only move strength of
victory are worth at least 7 times less than any other.

### Ordering rivals by threat doesn't make week 1 cheaper

The idea: keep the full tiebreaker detail only for the biggest threats, the
rivals most likely to end level with us, and count any tie with another team
in it against the pick. A table could carry that where it can't carry all 15
rivals ([step 6](../../issues/provable-9-rules-among-rivals-in-the-tables.md)).

Sampled for the Bears in 2026, as [above](#what-the-tables-have-to-work-out):
80,000 seasons before week 1 and 40,000 before the others, every step before
strength of victory, games with a team of the conference and not our own.
**Samples, not proofs.** In brackets, with the same tie carried the same way
after both results.

| Before week | Games | All 15 rivals in detail | Top 2 | Top 4 | Top 6 | Top 8 | Top 11 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 9 | 5 (7) | 0 | 0 | 0 | 0 | 1 (2) |
| 5 | 8 | 8 | 1 | 1 | 1 | 1 (2) | 6 (7) |
| 9 | 11 | 6 (7) | 2 (3) | 5 (6) | 6 | 6 | 6 (7) |
| 13 | 9 | 6 | 4 (5) | 4 (5) | 6 | 6 | 6 |

The other cut step 6 suggests, by how many rivals are level and not by which,
does no better early. Working out only the finishes with at most this many
rivals level with us:

| Before week | Games | Any number | At most 1 | 2 | 3 | 4 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 9 | 5 (7) | 0 | 0 | 0 | 0 (1) |
| 5 | 8 | 8 | 1 | 1 | 1 | 3 |
| 9 | 11 | 6 (7) | 1 (2) | 3 (4) | 5 (6) | 6 |
| 13 | 9 | 6 | 2 | 4 (5) | 5 (6) | 6 |

What it says:

- **Before week 1 every rival is a threat.** Nobody has played, so any of the
  15 can end level with us. Before week 1 a close finish has three or more
  rivals level four times in ten, and five or more about one time in fourteen.
  Leaving any of them out loses every game.
- **From the middle of the season six threats are enough**, for a team that is
  ahead as the Bears were. That is one game more than the tables can carry
  today (5 before weeks 9 and 13), and those are the weeks the tree is
  working back toward anyway.
- **So the order of threats is no short cut to week 1.** As a whole it adds
  about one game in the middle weeks and nothing early, and it isn't being
  built. Step 6 still needs a way to carry all 15 rivals' games among
  themselves.
- **The grid still earns its place**: it is how the method is explained, and
  a list of a team's biggest threats for fans is its rows in order, with no
  rule of its own. What a row is, and how the 1 seed, the division and a wild
  card go in one list, is in [its own plan](2026-12-biggest-threats.md).

The sampling program is not in the repo and never will be.

## Steps

1. **Built.** The tables of [`swing`](../../clinch/src/swing/mod.rs), starting
   from last season's record. `bear_down swings --week 1` prints them, with
   what they rest on first. [What the build found](#what-the-build-found) is
   below.
2. **Built.** The exact tree in every week, one curve for the whole season, and
   its answers in the guide file (`proven`).
3. **Built.** Positions that are alike are merged, as above, beside the exact
   tree (`clinch/src/side/merge.rs`).
4. **Built.** A proven limit on how often this game itself turns a tie on
   strength of victory around, where the level teams have played their games
   (`clinch/src/side/level.rs`, theorem 5). [What it gives](#what-the-limit-on-strength-of-victory-gives)
   is above. What the tables need is
   [its own to-do](../../issues/provable-11-a-limit-on-strength-the-tables-can-add-up.md).
5. [Tables that are a proof](../../issues/provable-7-exact-tables-from-week-1.md):
   the sum over close finishes, with every division's own order worked out and
   each rival of another division judged against our team alone. It needs
   that to-do. Sampled reach: a tenth of the games before week 1, a quarter
   before week 13.
6. [The rules among rivals in the tables](../../issues/provable-9-rules-among-rivals-in-the-tables.md):
   sweeps and head to head among the rivals, then common games between
   divisions. Sampled reach before week 1: 200 of 320, and 225 with the same
   tie carried the same way. They must agree with the tree wherever both give
   an answer.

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

Step 5 will take longer to run than the tables do now: each division keeps
about five times the cases, and each game is added up for both results and for
each of its two teams being close. A rough guess, not measured, is 30 times
today's work, so about 3 minutes for one team before week 1 on four cores, and
far over the plan for all 32. The plan stays at most 10 minutes a week for all
teams, so step 5 is measured for one team first and turned on only when it
fits.

## Downsides

- About a quarter of a team's conference games in week 1 are too small to
  matter, and more won't be proven.
- A team that changed a lot since last season starts in the wrong place.
- Until steps 3 to 5 are done, most games before week 16 have no proof, and
  say so.
