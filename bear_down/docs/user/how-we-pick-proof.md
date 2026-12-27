# Nerds here: the full proof

> **This is a proposal**, like [the page it belongs to](how-we-pick.md). The
> numbers come from a trial. [Section 9](#9-what-the-trial-did-not-cover) lists
> where the trial fell short of this text.

This is the math behind [How we pick a side](how-we-pick.md). It should be enough to check us, or to write your own version and
compare.

A pick is the side that helps our team, not a guess at who wins the game.
Chances come in only because what a result is worth depends on how the other
games go.

## 1. Definitions

- **Games left.** The regular-season games with no result yet. *g* is the one
  we want a side for. *N* is all the others.
- **Finish.** A result (home win, away win or tie) for every game left, and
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
   independently, and the Super Bowl is 50-50. *h* is between 0.513 and
   0.593 ([section 7](#7-where-the-home-rate-comes-from)).
2. **The curve.** Take a game *i* in *N* and any results of games decided
   before it. Given that *i* isn't tied, its home team wins with the curve's
   chance ([section 6](#6-where-the-curve-comes-from)), worked out from the
   records on the day of the pick and then frozen.
3. **This game stands apart.** The law of *ω* is the same whichever side wins
   *g*.
4. **Ties are rare.** Whatever happened before it, a game is tied with a
   chance between 0 and 0.01.
5. **Points aren't guessed.** Where a tiebreaker comes down to points or a
   coin toss, nothing is assumed about who wins it, except that when *g*'s
   two results leave the very same tie, it comes out the same way.

"Before" in axioms 2 and 4 means the order in which the proof goes through the
games.

Axiom 3 lets us write `Δ` as one average over *ω*. It is an approximation, and
we know one way it is off: *g*'s result changes the two teams' records, so
next week's curve would move a little. That is why the records are frozen.
A team that rests its starters after *g* is the bigger worry.

## 3. What a seed is worth

Work through the 2³ first rounds, 2² second rounds and 2 conference finals:

| Seed | `V` as a polynomial in *h* | h = 0.55 | 0.568 | 0.59 |
| --- | --- | --- | --- | --- |
| 1 | h²/2 | .1513 | .1613 | .1740 |
| 2 | h³ − h⁴ | .0749 | .0792 | .0842 |
| 3 | 2h³ − 4h⁴ + 2h⁵ | .0674 | .0684 | .0690 |
| 4 | 7/2·h³ − 10h⁴ + 19/2·h⁵ − 3h⁶ | .0623 | .0614 | .0597 |
| 5 | 7/2·h² − 27/2·h³ + 39/2·h⁴ − 25/2·h⁵ + 3h⁶ | .0510 | .0467 | .0415 |
| 6 | 3/2·h − 11/2·h² + 15/2·h³ − 9/2·h⁴ + h⁵ | .0476 | .0427 | .0370 |
| 7 | (1 − h)³/2 | .0456 | .0403 | .0345 |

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
as good when the home side wins *g*, and for some *ω* without a tied game it
is better, then `Δ > 0` for every *h* strictly between ½ and 1 and every law
of *ω* that the axioms allow.

**Proof.** By theorem 1, `d(ω) ≥ 0` for every *ω*, and `d(ω) > 0` for one
without ties. By axioms 2 and 4 no game's home win, or away win, has chance
0, so that one has a positive chance. (If it turns on points or a coin toss,
it doesn't count as better.) The average of such numbers is positive. ∎

It needs only the bracket and axioms 3 and 5, and that no result is
impossible. Chiefs over 49ers is one of
these for the Bears.

## 5. When the seeds pull both ways

Now the axioms have to do some work. Go through the games of *N* one at a
time. A **node** is a list of results so far. Its children add a home win, an
away win or a tie of the next game. A **leaf** is a node from which the seed is
settled for both results of *g*, or where we stop.

For the pick "home side of *g*", give every leaf a number `low` that is no
more than `d(ω)` for each *ω* that goes through it. If the seeds are settled,
that is `d` itself. If they aren't, it is `V` of the worst seed still possible
with the home side winning, less `V` of the best seed still possible with
the away side winning.

Now define `L(node)`:

- at a leaf, `L = low`;
- at any other node, let *p* be the curve's chance that the home team wins the
  next game, let

  `M(t) = (1−t)·(p·L(home) + (1−p)·L(away)) + t·L(tie)`

  and let `L(node)` be the smaller of `M(0)` and `M(0.01)`.

**Theorem 3.** For every law of *ω* that axioms 2 and 4 allow, `Δ ≥ L(root)`. So
if `L(root) > 0`, the pick is proven.

**Proof.** Fix such a law. For a node *v* that it reaches with a positive
chance, let `E(v)` be the average of `d(ω)` given that *v* is reached. We show
`E(v) ≥ L(v)`, from the leaves up.

*Leaf.* `low` is at most `d(ω)` for each *ω* through *v*, so it is at most
their average.

*Other nodes.* Let *t* be the law's chance of a tie at *v*. By axiom 2,
`E(v) = (1−t)(p·E(home) + (1−p)·E(away)) + t·E(tie)`. By the step before, each
`E` on the right is at least its `L`, so `E(v) ≥ M(t)`. And `M(t)` is a straight
line in *t*, so between t = 0 and t = 0.01 it is at least the smaller of its two
ends, which is `L(v)`.

A child that the law never reaches has weight 0 and can be left out of the
sum. At the root, `E = Δ` by axiom 3. ∎

**Stopping early is safe.** A leaf where we stopped has a `low` that is true and
probably poor. So running out of time can lose a pick. It can't make a wrong
one. To prove the away side, swap the two sides of *g*.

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
Bernstein form on [0.513, 0.593] with n = 6: `V(s) = Σ cⱼ(s) Bⱼ(t)`. In
percent:

| Seed | c₀ | c₁ | c₂ | c₃ | c₄ | c₅ | c₆ |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 13.16 | 13.84 | 14.55 | 15.27 | 16.02 | 16.79 | 17.58 |
| 2 | 6.57 | 6.91 | 7.24 | 7.56 | 7.88 | 8.19 | 8.49 |
| 3 | 6.40 | 6.55 | 6.68 | 6.78 | 6.85 | 6.90 | 6.91 |
| 4 | 6.28 | 6.30 | 6.28 | 6.24 | 6.17 | 6.07 | 5.94 |
| 5 | 5.96 | 5.66 | 5.35 | 5.03 | 4.71 | 4.39 | 4.08 |
| 6 | 5.85 | 5.44 | 5.05 | 4.67 | 4.30 | 3.95 | 3.63 |
| 7 | 5.78 | 5.30 | 4.86 | 4.44 | 4.06 | 3.70 | 3.37 |

**Theorem 4.** Work out `L(root)` seven times, using column `cⱼ` in place
of `V`. If all seven are positive, the pick is proven for every *h* in the
range.

**Proof.** For any allowed law, `Δ(h) = Σⱼ Bⱼ(t) Δⱼ`, where `Δⱼ` is the swing
with column `cⱼ` as the worth of the seeds. Theorem 3 uses only one thing about
`V`: that it falls from the 1 seed to the 7 and to "out", which is what makes
`low` right at a leaf that isn't settled. Every column of the table falls that
way. So theorem 3 holds for each column, and each `Δⱼ` is positive. The `Bⱼ(t)`
are at least 0 and add up to 1. So `Δ(h) > 0`. ∎

## 6. Where the curve comes from

**Data.** Regular-season games, 2001 to 2025, from
nflverse, a free public NFL data project, week 10 and later, without
ties and neutral sites: 3,143 games. Early weeks are left out because a
record after three games says little.

**Model.** With *x* the home team's win percentage less the away team's,
before the game:

`odds = e^(0.273 + 2.498·x)`, `chance = odds / (1 + odds)`

It is a logistic regression, fitted by maximum likelihood. Standard errors
are 0.038 and 0.143. At a neutral site, 0.273 is left out.

**Does it bundle weak and strong teams?** We let the slope depend on how good
the two teams are, by adding the gap times (the average of the two records
less one half). Its coefficient is −0.63 with a standard error of 1.11, and
the log-likelihood gains 0.16. A likelihood-ratio test wants about 1.9 at the
5% level. Adding the average on its own does no better: +0.20 with a standard
error of 0.26. Among games with about the same gap, the better record won
this often (an average record under .400 is weak, .600 and up is strong):

| Gap | Weak pairs | Middle | Strong pairs |
| --- | --- | --- | --- |
| Under .1 | 54% | 55% | 56% |
| .1 to .2 | 55% | 57% | 56% |
| .2 to .3 | 63% | 69% | 62% |
| .3 to .5 | 73% | 75% | 72% |
| Over .5 | 80% | 79% | 76% |

**Is it steady?**

| Seasons | Home edge (0.273) | Slope (2.498) |
| --- | --- | --- |
| 2001 to 2008 | 0.305 ± 0.068 | 2.52 ± 0.25 |
| 2009 to 2017 | 0.294 ± 0.065 | 2.58 ± 0.24 |
| 2018 to 2025 | 0.221 ± 0.066 | 2.39 ± 0.25 |

**Does it predict?** Each season from 2011 to 2025, using a curve fitted only
to the seasons before it:

| Curve said | Games | Said, on average | Home team won |
| --- | --- | --- | --- |
| 20 to 30% | 98 | 26% | 28% |
| 30 to 40% | 209 | 36% | 34% |
| 40 to 50% | 336 | 45% | 44% |
| 50 to 60% | 389 | 55% | 52% |
| 60 to 70% | 440 | 65% | 64% |
| 70 to 80% | 289 | 75% | 78% |
| 80 to 90% | 115 | 83% | 80% |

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
| 2001 to 2025 | 56.8% | 54.9% to 58.6% |
| 2021 to 2025 | 55.3% | 51.3% to 59.3% |
| **Axiom 1** | | **51.3% to 59.3%** |

The rule looks at no pick, and it is applied once a year, with the curve. We
didn't start with it. Our first range was the 25 seasons' alone, set after we
had seen what it did to a pick we liked. A reviewer objected, rightly. The
wider range makes that pick a close call ([section 10](#10-three-examples)).

## 8. What if the curve is off?

The curve is fitted to 3,143 games, so its two numbers have an error of their
own. Would we want a different team to win if they were a little different?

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

- **Ties** in games still to play. The real build has the third branch.
- **2022**, when one game was never played, and 2001, before the league had 32
  teams.
- **Every branch.** Branches with a chance under one in a million were cut and
  counted against the pick, except in section 10, where none was cut.

## 10. Three examples

The Bears, 12-3, before the Sunday games of week 16. `Δ` is on the curve with
*h* = 0.568, in points of Super Bowl chance:

| Pick | `Δ` | Proven for |
| --- | --- | --- |
| Chiefs over 49ers | 0.73 | Every law (theorem 2) |
| Saints over Cardinals | 0.01 | Every law (theorem 2) |
| Giants over Lions | 0.28 | The curve (theorems 3 and 4) |

**Saints over Cardinals** matters only when the Bears and 49ers tie for the 1
seed on record. The Bears beat the Saints, and the 49ers beat the Cardinals.
A Saints win never hurts and hardly ever matters. How sure a pick is and how
much it matters are two different things.

**Giants over Lions** is the other way around. A Giants win adds 9.0 points to
the chance of the 4 seed or better, and takes 0.1 off the chance of the 1
seed. On the curve the Giants are clearly better. But look at the seed table
at the low end of axiom 1: the 2 to 4 seeds are worth 6.3 to 6.6 and the 5 to
7 seeds 5.8 to 6.0. When home field is worth that little, winning the
division hardly helps on the road to a title, and the 1 seed is still worth
twice the rest. The Giants are still ahead there, but only by 0.05. So it is a
closer call than 0.28 makes it look.

**The Vikings and Giants at Lions**, 10-5. A Lions win raises the chance of
the 6 seed or better by 6.8 points. A Lions loss raises the 5 seed or better
by 7.2. A lower seed number is better, so the two pull against each other.
What is left is 0.01 points for the Giants, over the whole range of *h*. It is
proven, and it is as close as a pick gets.

## 11. How to prove us wrong

- Find a finish where a "right in every finish" pick gives a worse seed.
- Find a law that meets the five axioms and makes `Δ` negative for a pick we
  call proven. That would be a mistake in theorem 3, or in our program.
- Show that an axiom is off by enough to matter. Axioms 2 and 3 are where we
  would look.
