# Nerds here: the full proof

> Bear Down picks this way wherever the proof can be finished, as [the page it
> belongs to](how-we-pick.md) says. The numbers come from a trial. [Section 9](#9-what-the-trial-did-not-cover) lists
> where the trial fell short of this text.

This is the math behind [How we pick a side](how-we-pick.md). It should be enough to check us, or to write your own version and
compare.

A pick is the side that helps our team, not a guess at who wins the game.
Chances come in only because what a result is worth depends on how the other
games go.

## 1. Definitions

- **Games left.** The regular-season games with no result yet. *g* is the one
  we want a side for. *N* is all the others.
- **Finish.** A winner for every game left, and
  who comes out ahead wherever a tiebreaker comes down to points or a coin
  toss. *ω* is all of that except *g*'s result.
- **Seed.** `s(x, ω)` is our team's seed, 1 to 7, or "out", when *g* ends *x*
  and the others end *ω*, by the league's tiebreakers.
- **Home rate.** *h* is the chance the home team wins between equal teams.
- **Worth of a seed.** `V(s)` is the chance that a team with seed *s* wins the
  Super Bowl, by axiom 1. `V(out) = 0`.
- **Difference.** `d(ω) = V(s(home side wins g, ω)) − V(s(away side wins g, ω))`:
  what the home side winning *g* is worth when the rest goes *ω*.
- **Swing.** `Δ`, the expected value of `d(ω)`. We root for the home side of
  *g* when `Δ > 0`, and for the away side when `Δ < 0`.

A pick is **proven** when `Δ` has the same sign for every probability law of
*ω* that the axioms allow and every *h* they allow.

## 2. Axioms

1. **The bracket.** `V(s)` is the chance in today's bracket: seven seeds, no
   game for the 1 seed in the first round, the lowest seed left visiting
   the highest in each round. The home team wins each game with chance *h*,
   independently, and the Super Bowl is 50-50. *h* is between 0.515 and
   0.584 ([section 7](#7-where-the-home-rate-comes-from)).
2. **The curve.** Take a game *i* in *N* and any results of games decided
   before it. Its home team wins with the curve's chance ([section 6](#6-where-the-curve-comes-from)), worked out from the
   records on the day of the pick and then frozen.
3. **This game stands apart.** The law of *ω* is the same whichever side wins
   *g*.
4. **No ties to come.** Every game left ends in a win or a loss. A tie that was
   already played counts in the records. There were 15 in 6,471 games, and
   leaving them out makes the search far smaller.
5. **Points aren't guessed.** Where a tiebreaker comes down to points or a
   coin toss, nothing is assumed about who wins it, except that when *g*'s
   two results leave the very same tie, it comes out the same way.

"Before" in axiom 2 means the order in which the proof goes through the
games.

Axiom 3 lets us write `Δ` as one average over *ω*. It is an approximation, and
we know one way it is off: *g*'s result changes the two teams' records, so
next week's curve would move a little. That is why the records are frozen.
A team that rests its starters after *g* is the bigger worry.

## 3. What a seed is worth

Work through the 2³ first rounds, 2² second rounds and 2 conference finals:

| Seed | `V` as a polynomial in *h* | h = 0.55 | 0.571 | 0.59 |
| --- | --- | --- | --- | --- |
| 1 | h²/2 | .1513 | .1630 | .1740 |
| 2 | h³ − h⁴ | .0749 | .0799 | .0842 |
| 3 | 2h³ − 4h⁴ + 2h⁵ | .0674 | .0685 | .0690 |
| 4 | 7/2·h³ − 10h⁴ + 19/2·h⁵ − 3h⁶ | .0623 | .0612 | .0597 |
| 5 | 7/2·h² − 27/2·h³ + 39/2·h⁴ − 25/2·h⁵ + 3h⁶ | .0510 | .0460 | .0415 |
| 6 | 3/2·h − 11/2·h² + 15/2·h³ − 9/2·h⁴ + h⁵ | .0476 | .0419 | .0370 |
| 7 | (1 − h)³/2 | .0456 | .0395 | .0345 |

A check you can do by hand: the 1 seed hosts two games and then plays the
Super Bowl, so `h·h·½`. The 7 seed always travels, so `(1−h)³·½`. The
column adds up to one half, because each conference wins half the time.

## 4. A better seed never hurts

**Theorem 1.** For every *h* strictly between ½ and 1,
`V(1) > V(2) > … > V(7) > V(out) = 0`.

**Proof.** Any polynomial `p` of degree at most *n* can be written on an
interval as `Σ bⱼ Bⱼ(t)`, where *t* runs from 0 to 1 over the interval and
`Bⱼ(t) = C(n,j) tʲ (1−t)ⁿ⁻ʲ` (its Bernstein form). For *t* strictly
between 0 and 1 every `Bⱼ(t)` is positive. So if no `bⱼ` is negative and one
is positive, `p` is positive inside the interval. On [½, 1] with n = 6 the
coefficients are, rounded:

| Difference | b₀ … b₆ |
| --- | --- |
| V(1) − V(2) | .0625, .0833, .1125, .1562, .2250, .3333, .5 |
| V(2) − V(3) | 0, .0104, .0292, .0563, .0833, .0833, 0 |
| V(3) − V(4) | 0, .0078, .0187, .0281, .0250, 0, 0 |
| V(4) − V(5) | 0, .0208, .0354, .0312, .0083, 0, 0 |
| V(5) − V(6) | 0, .0078, .0063, 0, 0, 0, 0 |
| V(6) − V(7) | 0, .0052, .0021, 0, 0, 0, 0 |

None is negative. (The zeros are exact: they were computed with fractions.)
`V(7) = (1−h)³/2` is positive below 1. ∎

**Theorem 2 (right in every finish).** If for every *ω* the seed is at least
as good when the home side wins *g*, and for some *ω* it is better, then `Δ > 0` for every *h* strictly between ½ and 1 and every law
of *ω* that the axioms allow.

**Proof.** By theorem 1, `d(ω) ≥ 0` for every *ω*, and `d(ω) > 0` for one. By
axioms 2 and 4 no game's home win, or away win, has chance 0, so that one has a
positive chance. (If it turns on points or a coin toss,
it doesn't count as better.) The average of such numbers is positive. ∎

It needs only the bracket and axioms 3 and 5, and that no result is
impossible. Chiefs over 49ers is one of
these for the Bears.

## 5. When the seeds pull both ways

Now the axioms have to do some work. Go through the games of *N* one at a
time. A **node** is a list of results so far. Its two children add a home win or
an away win of the next game. A **leaf** is a node from which the seed is
settled for both results of *g*, or where we stop.

For the pick "home side of *g*", give every leaf a number `low` that is no
more than `d(ω)` for each *ω* that goes through it. If the seeds are settled,
that is `d` itself. If they aren't, it is `V` of the worst seed still possible
with the home side winning, less `V` of the best seed still possible with
the away side winning.

Now define `L(node)`:

- at a leaf, `L = low`;
- at any other node, let *p* be the curve's chance that the home team wins the
  next game, and let

  `L(node) = p·L(home) + (1−p)·L(away)`

**Theorem 3.** For every law of *ω* that axioms 2 and 4 allow, `Δ ≥ L(root)`. So
if `L(root) > 0`, the pick is proven.

**Proof.** Fix such a law. For a node *v* that it reaches with a positive
chance, let `E(v)` be the average of `d(ω)` given that *v* is reached. We show
`E(v) ≥ L(v)`, from the leaves up.

*Leaf.* `low` is at most `d(ω)` for each *ω* through *v*, so it is at most
their average.

*Other nodes.* By axioms 2 and 4, `E(v) = p·E(home) + (1−p)·E(away)`. By the
step before, each `E` on the right is at least its `L`, so `E(v)` is at least
`p·L(home) + (1−p)·L(away)`, which is `L(v)`.

A child that the law never reaches has weight 0 and can be left out of the
sum. At the root, `E = Δ` by axiom 3. ∎

**Stopping early is safe.** A leaf where we stopped has a `low` that is true and
probably poor. So running out of time can lose a pick. It can't make a wrong
one. To prove the away side, swap the two sides of *g*.

**Stopping where nothing is left to decide.** Once our team can't make the
playoffs whatever happens, every *ω* through the node has `d(ω) = 0`, so it is a
leaf with `low = 0`. The same goes for a seed that no longer depends on *g*. This
loses nothing and saves most of the work.

**The week plays no part.** Theorems 1 to 4 hold with any number of games left.
What changes over a season is only how much of the tree a computer gets through.

### Ties for strength of victory

Many finishes come down to strength of victory: the win percentage of the
teams you beat. When two teams are tied and have the same number of wins, the
one whose beaten opponents won more in total is ahead. The margin is then a
sum: a start, plus for each game left a number that depends only on that
game's result. If that margin is zero, strength of schedule decides, and its
margin is a sum of the same kind.

So below such a node, two branches agree on everything that still matters if
they have the same games left and the same **four** margins:
strength of victory and strength of schedule, each with the home side winning
*g* and with the away side winning it. Those branches have the same `L`, so we
keep one number for each set of margins and apply the same recursion. The
proof of theorem 3 doesn't change, because the merged branches have equal
values. Where all four are zero, axiom 5 applies. Where three or more teams
are still tied, we don't merge: the tree goes on.

(An earlier version kept only the strength of victory margin. A reviewer
found that this can merge branches that end in different seeds, because a
team you lost to counts for strength of schedule and not for victory.)

### Every home rate at once

`L` was worked out for one *h*. Axiom 1 allows a range. Write each `V(s)` in
Bernstein form on [0.5157, 0.5836] with n = 6: `V(s) = Σ cⱼ(s) Bⱼ(t)`. In
percent:

| Seed | c₀ | c₁ | c₂ | c₃ | c₄ | c₅ | c₆ |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 13.30 | 13.88 | 14.48 | 15.09 | 15.72 | 16.37 | 17.03 |
| 2 | 6.64 | 6.92 | 7.20 | 7.48 | 7.75 | 8.02 | 8.28 |
| 3 | 6.43 | 6.56 | 6.66 | 6.75 | 6.82 | 6.87 | 6.89 |
| 4 | 6.28 | 6.29 | 6.28 | 6.25 | 6.20 | 6.12 | 6.03 |
| 5 | 5.90 | 5.64 | 5.38 | 5.11 | 4.84 | 4.57 | 4.30 |
| 6 | 5.77 | 5.42 | 5.09 | 4.76 | 4.45 | 4.15 | 3.86 |
| 7 | 5.68 | 5.28 | 4.91 | 4.55 | 4.22 | 3.90 | 3.61 |

**Theorem 4.** Work out `L(root)` seven times, using column `cⱼ` in place
of `V`. If all seven are positive, the pick is proven for every *h* in the
range.

**Proof.** For any allowed law, `Δ(h) = Σⱼ Bⱼ(t) Δⱼ`, where `Δⱼ` is the swing
with column `cⱼ` as the worth of the seeds. Theorem 3 uses only one thing about
`V`: that it falls from the 1 seed to the 7 and to "out", which is what makes
`low` right at a leaf that isn't settled. Every column of the table falls that
way. So theorem 3 holds for each column, and each `Δⱼ` is positive. The `Bⱼ(t)`
are at least 0 and add up to 1. So `Δ(h) > 0`. ∎

### When a game can only turn a tie around

Adding up every set of margins can take millions of cases at one node. Often
the game is far from the race: the same teams are level with ours whoever
wins *g*, none of them plays in *g*, and they have all played their own games.
Everything before strength of victory is then fixed, and it is the same after
both results. *g* can only do one thing: turn a tie on strength around.

Take two of the level teams, and let `m` be the strength of victory margin
between them with *g* left out. Every other game left adds one term to `m`.
*g* adds `a` to it when its home side wins and `b` when its away side wins.
Call the pair **turned** when `m + a` and `m + b` aren't both above zero or
both below it. That is so just when `m` ends in the stretch from
`−max(a, b)` to `−min(a, b)`.

**Theorem 5 (a tie is seldom turned).** At such a node, let `q` be the sum,
over the pairs of level teams, of the chance that the pair is turned. Let
`open` be `low` with every tie on strength left open, zero if that is above
zero. Then the average of `d(ω)` over the finishes through the node is at
least `q · open`.

**Proof.** Take a finish in which no pair is turned. Between any two level
teams the margin is above zero after both results, or below zero after both.
So strength of victory puts them in the same order both times, and no tie
goes on to strength of schedule or to points. Every earlier step is the same
too. The seed is the same, and `d(ω) = 0`. In any other finish
`d(ω) ≥ open`, as at any leaf. The chance of "any other finish" is at most
`q`, because the chance that one of several things happens is at most the sum
of their chances. `open` is zero or less, so the average is at least
`q · open`. ∎

**The chance that a pair is turned is exact.** The level teams' wins are
fixed, so each game left adds one of two known numbers to `m`. By axiom 2 it
does so with the curve's chance, whatever the other games did. Start with
the fixed part of `m`. For each game, split every value reached so far in
two, with that game's chance. After the last game, add up the chances of
the values in the stretch. That is one pass over the games for each pair.

If *g* moves no strength of victory between a pair (`a = b`), the pair can
only be turned when `m + a` ends on exactly zero and strength of schedule
then lands in its own stretch. Both chances are worked out the same way, and
the smaller one is used.

**What it buys.** A leaf whose ties aren't added up used to count against
the pick with the whole gap between the best and the worst seed. Now it
counts with that gap times `q`. In
week 15 of 2024, for the Bills, that made such leaves 30 to 60 times cheaper.
It settles only a few more games, because most games that run out of time
do so long before a node like this is reached. It never changes a side: it
is a `low` closer to the truth, and theorem 3 holds for any `low` that is
true.

## 6. Where the curve comes from

**Data.** Regular-season games, 2001 to 2025, from nflverse, a free public NFL
data project, every week, without ties and neutral sites: 6,391 games.

**A team's rating**, before a game:

`rating = (wins + 10·(0.5 + 0.4·(last − 0.5))) / (games + 10)`

where *last* is last season's win percentage and a tie is half a win. So in week
1 only last season counts, toned down, and by the end this season counts most.
The 10 and the 0.4 were the best of a coarse grid, on the same games. A finer
grid does no better out of sample.

**Model.** With *x* the home team's rating less the away team's:

`odds = e^(0.285 + 4.126·x)`, `chance = odds / (1 + odds)`

It is a logistic regression, fitted by maximum likelihood. Standard errors
are 0.027 and 0.180. At a neutral site, 0.285 is left out. There is one curve
for the whole season. An earlier version had a second one for week 10 on, from
this season's record alone. On those games the one curve does as well: −1,980.7
in log-likelihood against −1,981.2.

**Does it bundle weak and strong teams?** We let the slope depend on how good
the two teams are, by adding the gap times (the average of the two ratings
less one half). Its coefficient is −1.9 with a standard error of 2.4, and
the log-likelihood gains 0.32. A likelihood-ratio test wants about 1.9 at the
5% level. Adding the average on its own does no better: +0.11 with a standard
error of 0.32. Among games with about the same gap, the better rating won
this often (an average rating under .450 is weak, .550 and up is strong):

| Gap in rating | Weak pairs | Middle | Strong pairs |
| --- | --- | --- | --- |
| Under .05 | 47% | 49% | 48% |
| .05 to .1 | 59% | 56% | 58% |
| .1 to .15 | 63% | 66% | 61% |
| .15 to .25 | 68% | 71% | 69% |
| Over .25 | 77% | 76% | 75% |

**Is it steady?** The slope is. The home edge has gone down, which is why axiom 1
has a range.

| Games | Home edge (0.285) | Slope (4.126) |
| --- | --- | --- |
| 2001 to 2008 | 0.338 ± 0.047 | 3.97 ± 0.32 |
| 2009 to 2017 | 0.332 ± 0.045 | 4.27 ± 0.30 |
| 2018 to 2025 | 0.183 ± 0.046 | 4.16 ± 0.31 |
| Weeks 1 to 4 | 0.276 ± 0.053 | 3.95 ± 0.44 |
| Weeks 5 to 9 | 0.323 ± 0.051 | 4.31 ± 0.36 |
| Week 10 on | 0.270 ± 0.038 | 4.10 ± 0.24 |

**Does it predict?** Each season from 2011 to 2025, using a curve fitted only
to the seasons before it (14 games fell outside these rows):

| Curve said | Games | Said, on average | Home team won |
| --- | --- | --- | --- |
| 20 to 30% | 142 | 26% | 24% |
| 30 to 40% | 363 | 36% | 35% |
| 40 to 50% | 691 | 46% | 41% |
| 50 to 60% | 927 | 55% | 54% |
| 60 to 70% | 906 | 65% | 62% |
| 70 to 80% | 602 | 74% | 76% |
| 80 to 90% | 204 | 84% | 82% |

The third row is off by more than luck easily explains. The curve gave home
teams a little too much in games they were expected to lose narrowly, which
fits a home edge that has shrunk.

## 7. Where the home rate comes from

There were 6,471 regular-season games in the 25 seasons. Leaving out ties and
neutral sites, the home team won 56.2% of 6,391. Since 2021 it won 54.0%, give
or take 2.7. So home field may be shrinking, and one number from 25 years
isn't enough.

**The rule.** Fit the curve twice: to all 25 seasons, and to the last five.
Each gives a home rate for two teams with even records, and a 95% range for
it. The range in axiom 1 runs from the lowest end to the highest.

| Seasons | Even teams, home team wins | 95% range |
| --- | --- | --- |
| 2001 to 2025 | 57.1% | 55.8% to 58.4% |
| 2021 to 2025 | 54.4% | 51.6% to 57.2% |
| **Axiom 1** | | **51.6% to 58.4%** |

The rule looks at no pick, and it is applied once a year, with the curve. We
didn't start with it. Our first range was the 25 seasons' alone, set after we
had seen what it did to a pick we liked. A reviewer objected, rightly. The
wider range makes that pick a close call ([section 10](#10-three-examples)).

## 8. What if the curve is off?

The curve is fitted to 6,391 games, so its two numbers have an error of their
own. Would we want a different team to win if they were a little different?

This check is from the trial, on the older curve for week 10 on. We will repeat
it on the one curve.

For the last two weeks of 23 seasons (2002 to 2025 without 2022), all 32 teams
and every game of the others, we proved what we could, with a curve fitted
without the season in question. Seasons before 2020 had the bracket of their
time: six seeds, two byes. Then we did it all again with both numbers of the
curve two standard errors higher, and again two standard errors lower. That is
about as far off as the curve can reasonably be.

| Curve | Of the 2,700 picks: same | The other side | No longer proven | New picks |
| --- | --- | --- | --- | --- |
| Two standard errors lower | 2,684 | 3 | 13 | 15 |
| Two standard errors higher | 2,654 | 2 | 44 | 10 |

So 5 of 2,700 picks changed sides one way or the other. All five were very
close: the most any of them was worth was 0.02 points of Super Bowl chance.

Theorem 2's picks don't use the curve at all, so they can't change. They were
1,563 of the 2,700.

This is a check on the curve, not part of the proof. It says nothing about a
single game that goes against the records, such as a team that rests its
starters. No axiom covers that, and we don't claim it.

## 9. What the trial did not cover

- **The one curve.** Section 8 used the older curve for week 10 on.
- **Early weeks.** It covered the last two weeks only.
- **2022**, when one game was never played, and 2001, before the league had 32
  teams.
- **Every branch.** Branches with a chance under one in a million were cut and
  counted against the pick, except in section 10, where none was cut.

## 10. Three examples

The Bears, 12-3, before the Sunday games of week 16. `Δ` is on the curve with
*h* = 0.571, in points of Super Bowl chance:

| Pick | `Δ` | Proven for |
| --- | --- | --- |
| Chiefs over 49ers | 0.69 | Every law (theorem 2) |
| Saints over Cardinals | 0.01 | Every law (theorem 2) |
| Giants over Lions | 0.30 | The curve (theorems 3 and 4) |

**Saints over Cardinals** matters only when the Bears and 49ers tie for the 1
seed on record. The Bears beat the Saints, and the 49ers beat the Cardinals.
A Saints win never hurts and hardly ever matters. How sure a pick is and how
much it matters are two different things.

**Giants over Lions** is the other way around. A Giants win adds 9.2 points to
the chance of the 4 seed or better, and takes less than 0.1 off the chance of the
1 seed. On the curve the Giants are clearly better. But look at the seed table
at the low end of axiom 1: the 2 to 4 seeds are worth 6.3 to 6.6 and the 5 to
7 seeds 5.7 to 5.9. When home field is worth that little, winning the
division hardly helps on the road to a title, and the 1 seed is still worth
twice the rest. The Giants are still ahead there, but only by 0.06. So it is a
closer call than 0.30 makes it look.

**The Vikings and Giants at Lions**, 10-5. A Lions win raises the chance of
the 6 seed or better by 7.2 points. A Lions loss raises the 5 seed or better
by 8.2. A lower seed number is better, so the two pull against each other.
What is left is 0.02 points for the Giants, over the whole range of *h*. It is
proven, and it is as close as a pick gets.

## 11. How to prove us wrong

- Find a finish where a "right in every finish" pick gives a worse seed.
- Find a law that meets the five axioms and makes `Δ` negative for a pick we
  call proven. That would be a mistake in theorem 3, or in our program.
- Show that an axiom is off by enough to matter. Axioms 2 and 3 are where we
  would look.
