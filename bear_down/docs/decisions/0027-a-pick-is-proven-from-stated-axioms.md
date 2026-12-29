# 0027. A pick is proven from stated axioms, or there is no pick

- Status: Proposed. Jim agreed to the method in the chat of 2026-12-26 and
  27, and chose how sure a pick must be (point 4) on
  2026-12-27; he has yet to approve the pull request that adds this
- Date: 2026-12-27. Changed 2026-12-28, at Jim's asks: one method for every
  week, one curve, no ties to come and no simulation (points 3, 6 and 10)
- Changes: [0025](0025-a-scenario-for-every-magic-number.md) (points 3 and
  4: how goals combine, and the note on a split game),
  [0026](0026-clinching-answers-carry-proofs.md) (what a "depends" answer
  leads to) and [0024](0024-rules-first-then-ratings-then-odds.md) (where
  this proof runs, ratings and odds no longer make a pick). See
  [What changes](#what-changes-in-earlier-decisions)
- For fans: [How we pick a side](../user/how-we-pick.md), whose text Jim
  approved on 2026-12-27, and [the full proof](../user/how-we-pick-proof.md).
  Both are on the site as a proposal until the picks work this way

## Context

Jim, 2026-12-27: "So I wonder if we can formalize our leans somehow. So
that we can prove them assuming some reasonable axioms."

Decision 0026 proves what is certain. For most games it proves "it
depends": in some finish the team needs one side, in some finish the other.
Today such a game gets a side from an order of rules (0025), and the page
calls that "a strong lean", not a promise. This record turns the lean into a
theorem: with a few stated assumptions about how games go, one side is
better, and a computer checks the proof.

What Jim settled, in his words:

| Point | Jim |
| --- | --- |
| Limits on a game come from history | "Can we set our caps based on some historical precedence like [likelihoods] of a win between teams with certain win percentages" |
| How old the history may be | "the stats tables will be fixed at the beginning of the year and each year we just re-evaluate the tables with the new year of data. Let's also only go back 25 years" |
| Close records are close | "a 6-7 team is really not much worse than a 7-6 team" |
| One goal | "I like the weighting by the ultimate goal of winning the super bowl" |
| Chasing the 1 seed | "I think chasing the #1 seed is worthwhile even before you are fully safe" |
| Whether 25 years is enough | "I am not sure 25 years of football is statistically significant enough for that.. prove me wrong or rethink this part of it" |
| No math on the page | "how to present it to the user becomes increasingly confusing" |
| One method all season | "We should have one algorithm that works for the whole year from week 1 to the final week" and "having specific cutoffs seem like a bad pattern" |
| No simulation | "the goal would be a fully provable algorithm with zero simulation" |
| What comes first | "As long as the current week have fully proven picks then I'm happy. We can improve the algorithm more and more to try and get more future week's" |
| Ties | "Lets just assume no ties in the future" |
| Show the fans | "Make sure you document this all in great details as I want to present it to my fanbase to see if they agree", and a "nerds here" link to the full proof |

## Decision

### 1. One goal: the Super Bowl

A pick is who the fan should want to win, never a guess at who will. (Jim,
2026-12-27: "The picks aren't intended to be a guess at who we think should win
but rather who we want to win.") Chances of the other games come in only
because what a result is worth depends on them. Pages for fans say this first.
**No betting lines anywhere**, not in a pick, the proof or a check. Everything
comes from game results. (Jim, 2026-12-27: "Betting cannot be useful in a
mathematical proof as far as I am concerned.")

A side is better when it gives the team the better chance of winning the
Super Bowl. Each seed is worth its road to the title, and missing the
playoffs is worth nothing. No goal comes first by rule, no line says when a
team is "safe", and no weight is our opinion.

The road is today's bracket, worked out exactly: seven seeds, a week off for
the 1 seed, the best seed left hosting the worst, an even Super Bowl, equal
teams, and the home team winning as often as it does between even teams
(point 3):

| Home team wins | 1 seed | 2 | 3 | 4 | 5 | 6 | 7 | Out |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 51.6% | 13.3% | 6.6% | 6.4% | 6.3% | 5.9% | 5.8% | 5.7% | 0 |
| **57.1%** | **16.3%** | **8.0%** | **6.9%** | **6.1%** | **4.6%** | **4.2%** | **3.9%** | **0** |
| 58.4% | 17.0% | 8.3% | 6.9% | 6.0% | 4.3% | 3.9% | 3.6% | 0 |

A better seed is worth more at every home rate above half
([proven](../user/how-we-pick-proof.md#4-a-better-seed-never-hurts)). So when no finish gives the team a worse seed with this
side winning, and some finish gives it a better one, the side is right
whatever the weights: the strongest kind of pick.

### 2. What is worked out from the season, and what from history

The swing of a game (how much a result moves each seed's chance) comes from
the calculator going through this season's real schedule and tiebreakers.
It never comes from what past teams with the same record did: there are too
few of them. A table of how 6-4 and 7-3 teams fared was tried in the
discussion and dropped for that reason.

History answers one question, with thousands of games: how often does a team
win, given the two records and who is at home?

### 3. One curve, 25 seasons

Every team has a rating: this season's record, on top of last season's, toned
down. The home team's chance is a smooth curve of the gap between the two
ratings. It is the same curve from week 1 to the last week, fitted to every
decided game of 2001 to 2025 that wasn't at a neutral site: 6,391 games.

- `rating = (wins + 10 x (0.5 + 0.4 x (last season - 0.5))) / (games + 10)`
- `chance = 1 / (1 + e^-(0.285 + 4.126 x (home rating - away rating)))`

The standard errors are 0.027 and 0.180. At a neutral site the 0.285 is left
out. A tie that was played counts as half a win.

Jim chose on 2026-12-27, over starting all teams equal, that **week 1 starts
from last season's record, toned down**. This season's games take over as they
are played.

| Records, last season alike | Better team at home | Better team away |
| --- | --- | --- |
| Even | 57% | |
| 2-1 against 1-2 | 65% | 51% |
| 7-6 against 6-7 | 61% | 47% |
| 9-6 against 6-9 | 69% | 55% |
| 12-3 against 6-9 | 78% | 67% |
| 12-3 against 3-12 | 86% | 77% |
| Week 1, after 12-5 and 5-12 | 72% | 60% |

The first idea was a table with a row for each size of gap. The curve is
better: every game helps every estimate, so no row is thin, and a lopsided
matchup can't sit in the same row as a close one. That was Jim's worry about
7-6 against 6-7, and it was tested:

- **Close records are nearly even.** Of 610 games from week 10 on between teams
  one win apart with as many games played, the better record won 54% (50 to
  58): 62% at home and 46% away.
- **How good both teams are doesn't matter, only the gap.** Letting the
  curve bend with the average of the two ratings improves the fit by 0.3
  units of log-likelihood, where about 2 would be needed to call it real.
- **The slope is steady.** Fitted to 2001-08, 2009-17 and 2018-25 apart, it is
  4.0, 4.3 and 4.2, give or take 0.3. In weeks 1 to 4, 5 to 9 and 10 on it is
  3.9, 4.3 and 4.1. The home edge is 0.34, 0.33 and 0.18, each give or take
  0.05, so home field is worth less than it was.
- **It mostly holds out of sample.** Fitted only to the seasons before, it was
  within 3 points in every tenth of chances with 200 games or more, 2011 to
  2025, but one: games it put between 40% and 50% were won 41% of the time, not
  46%. The shrinking home edge is the likely reason.

**Until 2026-12-28 there were two curves**: this one for the early weeks and
another, of the plain gap in win percentage, fitted to week 10 on. Two curves
need a week to change over. The one curve does as well on the games from week 10
on (-1,980.7 in log-likelihood against -1,981.2), so the other is gone.

**The home rate for the bracket has a rule.** Fit the curve to all 25 seasons
and to the last five. Each gives a 95% range for even teams: 55.8% to 58.4%,
and 51.6% to 57.2%. A pick has to hold from the lowest end to the highest,
**51.6% to 58.4%**. Home field may be shrinking (home teams won 54.0% of all
games since 2021), and this covers both what was true for long and what may
be true now. The rule looks at no pick. [How it was
chosen](#how-the-home-range-was-chosen) is a story worth reading.

The curve is [a file in the repo](../../data/yearly-curve/curve.toml), with
[the games it was fitted to](../../data/yearly-curve/games.csv) next to it. It
is fixed before week 1 with the last 25 finished seasons, and refitted once a
year ([runbook](../runbooks/yearly-curve.md)).

### 4. History is right on average

A side is shown when it holds with every game left at the curve's chance, over
the whole range of home rates. Jim chose this on 2026-12-27 over two stricter
rules, where one other game or every other game could be far more lopsided than
its records say. Those would have hidden a fifth to two fifths of the sides,
Giants over Lions among them.

### 5. If the curve is a little off

The curve's two numbers have an error of their own. So in the trial, on the
curve for week 10 on, the sides for the last
two weeks of 23 seasons were proven again with both numbers two standard errors
higher, and lower. Of 2,700 sides, 5 turned around, each worth 0.02 points of
title chance or less, and at most 44 were no longer proven. 1,563 are right in
every finish and can't change. That is the answer to "is 25 years enough".
[provable-3](../../issues/provable-3-test-on-25-seasons.md) repeats it with the
real code and the one curve.

### 6. The axioms

1. **The bracket.** A seed is worth its road to the title between equal
   teams, with the home team winning 51.6% to 58.4% of the time (point 3).
2. **The curve.** Whatever else has happened, each game left goes the way of
   the curve: records decide the chance, and nothing else does.
3. **This game stands apart.** Its result doesn't change how the other games
   will go. This is an approximation: the result changes two teams' records,
   and the curve reads records. So records are frozen on the day of the pick.
4. **No ties to come.** A game still to be played ends in a win or a loss. A
   tie that was played counts in the records. It was 15 in 6,471 over the 25
   seasons. (Jim, 2026-12-28. Before, a game could be tied up to 1 time in
   100, which made the search far bigger for almost nothing.)
5. **Points aren't guessed.** A tiebreaker that would come down to points or
   a coin toss counts the same after either result of this game when it is
   the same tie, and against the pick otherwise.

### 7. The proof

The full text is in [the proof](../user/how-we-pick-proof.md). In short:

- **The proof is a tree over the games left**, as in 0026. Every game but this
  one goes by the curve's chance. The computer carries the total up. The number
  at the top is never above the true swing, so if it is over zero the side is
  proven.
- **A branch ends as soon as nothing below it can matter**: the team is out, or
  its seed is settled. Before week 16 of 2024 that leaves about 2,000 branches
  where there would be about 70 million.
- **Strength of victory needs no branches.** It is a sum with one term for
  each game (0026, lemma 3), and so is strength of schedule, which decides
  when the first is level. Branches that agree on both sums, for either
  result of this game, are worked out once.
- **Every unfinished branch counts against the pick**, so running out of
  time can lose a pick and never make a wrong one.
- **The range of home rates** is covered with seven sets of weights, which
  between them bound every rate in the range.

It goes in `bear_down/clinch` with a certificate and a check, like every
other answer there. The checker adds the tree up again.

### 8. What a fan sees

| The proof says | The page |
| --- | --- |
| Never worse in any finish, or proven from the axioms | "**Chiefs** over 49ers", and one plain reason |
| Can matter, and neither side is proven | At the bottom, under "Could go either way", with no side |
| Can't change the team's seed (exact-4) | Not listed; one line says how many there are |

No percentage, limit or word like "lean" is on the page. Games are in order
of how much they move the title chance on the curve. Games that matter only
through strength of victory or schedule come under "Only for a tiebreaker".
[The guide](../user/rooting-guide.md) gets one sentence: "We pick a side
only when it gives your team a better chance at the Super Bowl, going by how
teams with those records have done."

### 9. What it gives this week

The Bears are 12-3 before the Sunday of week 16, with ten games left this
week and 32 after them:

| Game | Side | Why it holds | What moves |
| --- | --- | --- | --- |
| 49ers at Chiefs | Chiefs | Right in every finish | The 1 seed, by about 8 points of chance |
| Cardinals at Saints, Jaguars at Cowboys, Panthers at Steelers, Titans at Raiders, Chargers at Dolphins | Saints, Jaguars, Panthers, Titans, Dolphins | Right in every finish | Strength of victory against the 49ers, by 0.1 points or less |
| Giants at Lions | Giants | Holds on the curve, over the whole range of home rates | The North by about 9 points, the 1 seed the other way by less than 0.1 |
| Browns at Ravens, Patriots at Jets, Buccaneers at Falcons | None | Can't change the Bears' seed | Nothing |

These agree with the named tests of
[exact-4](../../issues/exact-4-which-games-matter-and-how.md).

**Giants over Lions is a closer call than it looks.** On the curve it is worth
0.30 points of title chance. But most of what winning the North is worth on
the road to a title is a home game. If home teams win only 51.6% of games
between even teams, that shrinks to 0.06.

For the Vikings (10-5) the same game is as close as a pick gets. A Lions loss
makes the 5 seed or better likelier by about 8 points, a Lions win the 6 seed
or better by about 7. What is left is 0.02 points for the Giants.

## What changes in earlier decisions

| Decision | Was | Now |
| --- | --- | --- |
| 0025, point 4 | A split game goes to the side with more scenarios, then reward against safety ("own hands, and 2 results of help") | Retired. One goal, the title. Counting scenarios counts one result up to three times, since the 1 seed is also the North and a playoff spot |
| 0025, point 3 | A small note when a scenario disagrees with the pick | Retired: there is one goal, so nothing disagrees. The reason names what the pick moves |
| 0025, points 1, 2, 5 and 6 | Ledgers, magic numbers, `clinch.moves` | Kept. They write the reason, and they are the fallback in point 10 |
| 0026, points 1 and 9 | A mixed game goes to 0025's order, then the estimates | It goes to this proof. With no proof, no side |
| 0026, exact-7 | Chances added up with one fixed chance a game | The same tree with every game on the curve: one method, two uses |
| 0024 | Rules, then ratings, then odds | Where this proof runs, ratings and odds make no pick |
| BEAR-001, BEAR-024 | A game that counts toward a magic number always has a team to root for | It may be under "Could go either way". A requirement change, for Jim to approve with the page |

Until it is built, 0025's order stays on the page.

### 10. The same method in every week

*(Changed 2026-12-28.)* No week number, and no count of games left, decides
anything. Every game of every week is asked the same question by the same
program. It answers one of four things: a side, "can't change the seed",
"neither side is proven", or "ran out of time". Only the amount of work ends a
search, and an unfinished one never gives a side.

So the picks get more complete as the season goes on, and nothing about what
"proven" means changes. Of the 15 games a team isn't in, this many were
settled, a side or "can't change the seed", on average over the 32 teams:

| Before week | 2023 | 2024 | 2025 |
| --- | --- | --- | --- |
| 18 | 14.8 | 15 | 15 |
| 17 | 12.3 | 14.3 | 14.7 |
| 16 | 1.5 | 10.8 | 8.5 |
| 15 | 0.9 | 3.3 | 4.3 |
| 14 | 0 | 1.5 of 12.2 | 2.1 of 13.1 |

(Week 14 had byes. Measured just before games to come stopped ending tied in the build, which settles a few more.)

With more games left than that, almost nothing finishes yet. **The current week
comes first, then back toward week 1**
([the plan](../plans/2026-12-picks-from-week-one.md)). Nothing is played out at
random to fill the gap: a game without a proof is said to have none.

Picks and Schedule show the proven answers since 2026-12-29, every proven side
however small (Jim, 2026-12-28: "No, always pick a side"). A game that ran out
of time keeps its estimated pick, under "Our estimates, not proven yet" when
the page has proven sides too, so no week is empty (Jim, the same day).

### 11. What is built

`bear_down_clinch::side` proves the sides, and the guide file has them for the
current week in every week (`proven`, [its
shape](../rooting-json.md)). Picks and Schedule read them
(`web/src/proven_picks.rs`). The odds API's answer right after a final has none:
until the next build the page keeps what is true in every finish, and shows
estimates for the rest. The build says in one line
how many it proved and how many ran out of time. Each game gets a small try
first. When that settles none of a team's games, one game gets the full amount
of work, and the rest only if it settles.

## How it was checked

A throwaway program on top of `bear_down/clinch`, not in the repo, ran the
method on real standings. It is not the build. It used the curve for week 10
on. What it left out:

- 2022, when one game was never played;
- branches with a chance under one in a million, which count against the pick
  (none was left out for the Bears this week).

### How the home range was chosen

The range was set three times, and the order matters:

1. 52% to 64%, a guess. Giants over Lions wasn't proven.
2. 55% to 59%, the 25 seasons' own range. Giants over Lions was proven, and
   the first draft of this record showed it as a pick. It was chosen after
   seeing the first result.
3. A reviewer said that this is picking the range to save a pick, and was
   right. So this time the rule was written before the picks were run, though
   by someone who knew that a low end near 52% would lose this one. Taking the
   estimate of every five-season stretch gives 54.8% to 59.9%, but leaves out
   how unsure each estimate is, so the rule in point 3 counts that too. It is
   the stricter of the two. With the rule Jim then chose (point 4), Giants
   over Lions holds over all of it.

On 2026-12-28 the one curve took over, and the same rule gave 51.6% to 58.4%
in place of 51.3% to 59.3%. It is narrower because the one curve is fitted to
twice the games. Giants over Lions holds over both.

An independent review of the proof also found an error in how branches were
merged for strength of victory, now fixed in the proof and in the trial. All
the numbers here were worked out again after that.

## Alternatives

- **Play the season out at random** where the tree is too big, with a strict
  limit on the chance of a wrong side. It was built and gave a side in most
  games of week 1. Jim wants no simulation: "I firmly believe simulation is
  not necessary and a mathematical proof is possible" (2026-12-28).
- **One cap for every game** (no game past 80-20). Simple, but it calls a
  1-13 team at a 13-1 team as open as an even game.
- **Let one other game, or every one, go far off its records.** Purer proofs,
  but a fifth to two fifths of the sides disappear (point 4).
- **Playoffs first, then seeds**, with a line for when a team is safe. Jim
  asked what "safe" means, and there was no good answer. In the trial of
  the last two weeks, "playoffs first" and the title never proved opposite
  sides.
- **Betting lines**, for a game's chance or as a check. An early draft used them
  as a check. Jim ruled them out: a pick is who we want to win, and a fan can't
  check a line.
- **Keep the order of 0025.** It gives every game a side, and can't say why
  it is right.

## Cost at scale

For all 32 teams on four cores: 20 to 35 seconds in the early weeks, where the
search gives up fast, and at most 2.5 minutes in the last three. It runs when the site is built,
not in the odds computation, which has to be quick after a final. If a week should ever need more than 10
minutes, the limit on work goes down, and some games stay open.

| Scale | Extra money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1,000 MAU) | $0 | Build time, 2.5 minutes more at most | Eight pull requests, one for each to-do |
| 5x (5,000 MAU) | $0 | The same: the work doesn't grow with fans | None |
| 100x (100,000 MAU) | $0 | The same; static files are free to serve | None |

## Downsides

- **Most of the season has no proof yet** (point 10).
- **Fewer picks.** A fan sometimes sees "Could go either way" on a game that
  looks obvious.
- **"Proven" is only as good as the axioms**, and axiom 2 is an average. A
  star's injury or rested starters are not in it.
- **Some picks are very close**, as the Vikings' is, and the page shows them
  like any other. Order is the only hint.
- **A pick can come and go** when it sits near the edge.
- **Left out on purpose:** pride (winning the North for its own sake), who
  the team would meet, and how good the team is. A great team's road is
  easier than an equal team's.
- **A game's chance uses today's records**, also for games weeks away, and in week 1 for the whole season.

## To-dos

`bear_down/issues/provable-1` to `provable-8`, in the order each one says. They replace
`scenarios-2` and `scenarios-3`, and `scenarios-4` no longer adds a note.
