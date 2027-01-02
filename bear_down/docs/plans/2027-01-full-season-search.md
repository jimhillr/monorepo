# Plan: picks from a full season set, by greedy fill and search

- Status: a trial, measured 2026-12-31 to 2027-01-02, then tabled by Jim
  (2027-01-02: "Let's table this discussion. Document our findings and
  close the thread"). Nothing here is a proof, no pick changes and nothing
  on the site reads it
- Asked for by Jim, 2026-12-31: "For this attempt let's start from scratch.
  I have a new idea and don't want old ideas corrupting it. For this
  iteration, the idea is to have a pick for every single game. So the
  starting point is a list of 272 games with no results and the end point
  is 272 games with a desired result."
- Kept apart on purpose: this work read none of the earlier picks
  decisions, plans or code. It reused only plain facts: the schedule, the
  results and the standings and tiebreaker rules in
  [`core/src/standings.rs`](../../core/src/standings.rs)
- Code: the trial is not a crate. Its one source file is kept whole in
  [the trial's code](2027-01-full-season-search-code.md)
- To-do: [pick the full-season search up again](../../issues/full-season-search-pick-up-again.md)

## Summary

**The idea.** Fill in all 272 games for one selected team, S: known results
first, then a fast greedy guess for every open game, then a search that
changes one or a few results at a time and keeps a change when a score
improves. The open question all along was what the score should be.

**What was found.**

- The greedy fill is one lookup per game and is a good start. Early in a
  season it alone reaches seed 1 for nearly every team.
- Scoring one full set with the real rules takes about 2 microseconds, so
  a search of thousands of sets takes milliseconds. Speed is not the
  problem.
- The seed itself is the right judge but a poor guide: most single changes
  leave it the same, so a search has nothing to follow.
- Magic numbers are a good far-sighted guide but a proxy. Summed plainly
  they miss the true best seed in 6 or 7 of 96 checked cases.
- Sampling seasons to smooth the seed fails exactly where it matters, when
  the good outcome is rare.
- The best result came from using the seed as the judge, an exact average
  of the seed over all sets one result away as the smooth part, and the
  magic number guide only to break ties. Combined with the other searches
  it was never worse than any method, and its seed is proven best in 204
  of 256 cases.

**What is not decided.** Jim tabled the work before choosing. Whether the
magic number stays as the last tiebreak, and whether moves of several games
at once are worth their cost in the exact version, are both open. See
[Open, not decided](#open-not-decided).

## The method

1. **Known results** are filled in and never change. A real tie stays a
   tie. Every open game ends in a win or a loss (Jim: "No ties").
2. **S wins** every game it has left. The search does not change these.
3. **Greedy fill**, each game alone.
4. **Search**: change results, score the new set, keep it if better.

### The greedy fill

Jim, 2026-12-31: "The greedy rules should look at each game in isolation
since the set of games is the full season.. the idea of 'no longer can
catch you' doesn't really apply. If our metric is right then the gradient
descent stage should have these other scenarios come out naturally from the
math and not require specific rules and policies."

So every team gets one label from the schedule alone, and a game goes to
the team higher on this list. On equal labels the home team wins.

1. S itself
2. Other conference, on S's schedule
3. Other conference, not on it
4. Same conference, on S's schedule
5. Same conference, not on it
6. Division rival

The home rule splits each pair of rival games, because rivals meet once at
each home. Jim's first sketch put label 4 above label 3 ("if a team is on
bears schedule then they win, unless both are on bears schedule, then afc
teams win"). Both orders were run. The order above starts a little better
(average seed 3.58 against 3.78 on the first run's cases) and after the
search the two end level.

### The moves

- **Single flip.** Try every open game and take the best one.
- **Pair.** Change both games of a home and away pair.
- **Team sweep.** One team wins all its open games, or loses them all.
- **Record-neutral swap.** A team trades one open win for one open loss,
  so its record stays and who it beat changes.

"Single" below means the first move only. "All" means a bigger move is
tried when no single flip helps. After a search stops, it is restarted a
few times from its best set with two to seven random games changed, using
fixed dice, so every run gives the same answer.

Never built: reversing a loop where A beat B, B beat C and C beat A.

## How it was measured

- **256 cases**: all 32 teams at 8 points. 2026 after weeks 8, 12 and 15,
  2025 after weeks 10, 14 and 17, 2024 after week 17 and 2023 after week
  17. Data: [`season-2026-week-15.csv`](../../core/fixtures/season-2026-week-15.csv)
  and [`seasons.csv`](../../core/fixtures/seasons.csv).
- **96 checked cases**: the three points before a final week. Fifteen open
  games do not involve S, so all 32,768 sets were tried and the true best
  seed is known.
- **Average seed**: the seed the method's final set gives S under the real
  rules. Missing the playoffs counts as 8.
- **Best known**: how often a method reached the best seed any method had
  found for that case when the run was made. The bar rose as methods were
  added, so compare these within a table, not across tables.
- **Fragile games**: how many single open results would cost S its seed if
  they went the other way. Lower is safer.

## The pair magic number

Against one team T, in a finished set:

- d is T's wins minus S's wins (a tie counts half).
- Run the NFL's two-team tiebreak for S and T: head to head, then for
  rivals division record, common games and conference record, for other
  conference teams conference record and common games (at least four), then
  strength of victory and strength of schedule.
- If S is behind or level and T holds the tiebreak, M = d + 1.
- If S is ahead or level and S holds it, M = d - 1.
- Otherwise M = d.

Zero or below means S is ahead. Head to head and common games are about one
pair of teams, so they live in that pair's "plus one" and nowhere else.

A small fraction, under half a point, was added to the "plus one" for how
deep in the steps the tie was decided and how close it was. It moved the
plain sum from 89 to 90 of 96, so it matters little.

**A bug worth remembering.** The first version scored "behind by d but
holding the tiebreak" as d - 1 instead of d. Every sum looked worse than it
was, and two wrong conclusions were reported to Jim and then taken back. It
was found by printing one team's numbers and checking them by hand (the
2024 Falcons). Check a new score by hand on two teams before running it.

## Results: magic number scores

All moves, 8 restarts. Lower average seed is better.

| Score | Average seed | Best known, of 256 | True best, of 96 |
| --- | --- | --- | --- |
| Greedy fill alone | 4.14 | | |
| Seed only | 3.79 | 234 | 96 |
| Sum of M over the conference, floor of zero | 3.82 | 231 | 89 |
| The same, with the closeness fraction | 3.82 | 231 | 90 |
| Top 7 largest M, summed | 3.84 | 230 | 89 |
| M against the 7 teams in playoff seats, summed | 3.85 | 227 | 90 |
| Top 7 largest M, the 7th counting most | 3.74 | 248 | 94 |
| Division number first, then conference sum | 3.82 | 230 | 89 |
| Conference sum first, then division number | 3.82 | 231 | 90 |
| Three times the division number plus the sum | 3.82 | 230 | 89 |
| Nearer door first, then both sums | 3.81 | 232 | 91 |
| Nearer door first, then the top 7 list | 3.73 | 249 | 95 |
| The same, plus tiebreaker stock and the real division order | 3.71 | 249 | 96 |
| One number per seat, no real seed | 3.76 | 242 | 95 |
| One number per seat, plus the real seed | 3.71 | 249 | 96 |

What the names mean:

- **Division number**: the largest M against S's three rivals. Zero means S
  wins the division.
- **Top 7 list, the 7th counting most**: sort the conference's M values
  from largest to smallest. S has at most six teams ahead exactly when the
  7th is zero. The list is scored so the 7th matters most, then the 6th,
  up to the 1st.
- **Nearer door**: the smaller of the division number and the 7th largest
  M. There are two ways into the playoffs, and the search heads for the
  nearer one.
- **Tiebreaker stock**: S's conference record, then strength of victory,
  then strength of schedule. It only breaks ties between sets.
- **Real division order**: the division number is zero only when the real
  rules put S first in its division. A pair number cannot see a tie among
  three teams (the 2025 Buccaneers).
- **One number per seat**: a magic number for each seed from 1 to 7. Jim,
  2026-12-31: "I don't really like the per goal. It feels wrong."

Why the plain sums fall short: they count every team equally, and the
seeding rules do not. Before the last week of 2024 the Falcons were behind
more than six teams but needed to pass only one rival to win their
division. Any list that ignores divisions misses that. Putting the division
strictly first does worst of all, because a team with no real shot at its
division keeps chasing it and gives up a wild card.

### By week

Every team in 2024 and 2025, scored with the last magic number row above:

| After week | Teams reaching seed 1 | Open picks that move the main number | Move only the tiebreaker stock | Move nothing | Same pick as the week before |
| --- | --- | --- | --- | --- | --- |
| 0 | 100% | 0% | 46% | 54% | |
| 4 | 100% | 0% | 50% | 50% | 88% |
| 8 | 100% | 3% | 49% | 48% | 83% |
| 10 | 94% | 10% | 44% | 46% | 83% |
| 12 | 70% | 18% | 39% | 43% | 79% |
| 15 | 28% | 26% | 26% | 48% | 78% |
| 17 | 12% | 29% | 15% | 57% | 73% |

This is the method's main weakness. It describes the perfect world, where S
wins every game left. Through week 8 that world has every team at seed 1,
the score sits at its floor, and about half the picks are just the greedy
default.

## Results: the seed as a smoother value

Jim, 2027-01-02: "let's scrap the magic number. It is a bad proxy for what
really matters. Seed. The problem with seed is that it is an integer not
some real number that we can easily use in gradient descent."

Gradient descent does not fit picks that are a win or a loss: there is no
slope. The search above is its discrete cousin. Three ways to give the seed
a smooth part were tried.

| Score | Moves | Average seed | Best known, of 256 | True best, of 96 | Fragile games | Time per team |
| --- | --- | --- | --- | --- | --- | --- |
| Seed only | single | 3.86 | 226 | 96 | 2.0 | 1 ms |
| Seed, plus the average seed one result away | single | 3.80 | 236 | 96 | 0.5 | 150 ms |
| Seed, plus the average seed when each open game goes wrong 15% of the time (64 fixed draws) | single | 3.81 | 234 | 96 | 0.6 | 200 ms |
| Picks as chances from 0 to 1, expected seed from 4,096 sampled seasons | slopes | 3.76 | 243 | 96 | 0.6 | 1 to 2 s |
| Magic number score, for comparison | single | 3.73 | 246 | 96 | 2.8 | 5 ms |
| Seed, then the average one result away, then the magic number score | single | 3.73 | 248 | 96 | 0.9 | 230 ms |

- **The average seed one result away** is exact: about 255 real seeds, one
  for each open game going the other way, S's own games included. A seed 2
  that survives any single upset scores 2.00, a shaky one 2.03. Its sets
  are far safer, but it is short-sighted: when the next seed is three or
  four results away, every neighbor has the same seed.
- **Picks as chances** was the only form where gradient descent applies.
  Each game's slope was the average seed over sampled seasons where the
  home team won, minus the average where it lost. It did not beat the
  magic number score. 79% of picks never left the 40% to 60% range, and
  only 7% firmed up past 95%.

### Why sampling failed

Jim, 2027-01-02: "we can't play out the 2^272 possible seasons and a small
season sample is not good enough."

The 2026 Dolphins after week 12 show it. They needed a long chain of
results to reach the playoffs. In 4,096 sampled seasons they almost never
got in, so no game showed a slope and no pick moved: 0 of 87. With 40,960
samples the answer was the same. A search with the magic number score and
the bigger moves found seed 6 for them. Sampling sees what is common, and
this work hunts for the rare set. It is dropped.

## The exact version and its order

Two sets are compared in this order. Nothing in it is sampled.

1. The real seed.
2. The average seed over every set one result away.
3. Only if still level, the magic number score ("nearer door, top 7 list,
   tiebreaker stock").

Run as the last step after the other searches (start from the best seed
any of them found, then flip single games while this order improves):

- average seed 3.69, and never worse than the best any method found;
- 1.2 fragile games on average, 260 ms per team;
- **proven best in 204 of 256**: 96 by trying every set, 108 because the
  seed is 1 and nothing beats it;
- **only the best found in 52**: 12 at 2026 after week 12, 15 at 2025
  after week 14, 25 at 2026 after week 15.

Jim wrote, before the sampled trial's result had reached him: "I like the
idea. We are basically just setting a weight for each game of a season and
then once the weights are set it translates to a 0 o 1 and we evaluate the
actual seed and ensure it's always maximized (even including
tiebreakers)." The last half of that, the real seed as the judge with
tiebreakers, is what the exact version does. A weight per game that needs
no sampling was not built.

## Open, not decided

- **Does the magic number stay as the last tiebreak?** Without it the
  exact version is short-sighted. With it a proxy is back in the method,
  though it can never overrule the seed.
- **Moves of several games at once in the exact version.** A run was
  started and stopped when the work was tabled. One data point: for the
  2026 Dolphins after week 12, the exact version with all moves stays out
  of the playoffs without the magic number tiebreak and reaches seed 6
  with it. That seed 6 breaks if any one of 15 games goes wrong.
- **A lead below zero.** Jim first suggested letting a magic number go
  negative "so that it represents how far ahead you are", then chose a
  floor of zero. Going negative only after reaching zero might make early
  picks mean something. Not tried.
- **Steadier picks.** Keep last week's pick unless changing it improves
  the score. Not tried.

## Never tried

- The average seed two results away (about 32,000 seeds a set).
- A weight per game worked out exactly, with no sampling.
- Letting S's own games be open instead of locked as wins.
- Trying every set two weeks out (about 2^30 sets) to prove weeks 15 and
  16. Weeks 11 to 16 have no proof today unless the seed reached is 1.
- The loop reversal move.
- Seasons before 2023, and week 0 of any season but the ones above.

## How it sits with Bear Down's rules

[Changing how the picks are made](../../AGENTS.md#changing-how-the-picks-are-made)
asks for one method for any week, nothing played out at random, and no
weight that is our opinion. Against that:

- The sampled versions break "nothing is played out at random" and are
  dropped.
- The restarts use fixed dice. The answer is the same every run, but the
  dice are still a choice.
- The closeness fraction (0.06 a step, 0.15 for closeness) and the top 7
  weights (each place counts 8 times the one before) are opinions. The
  weights could be replaced by comparing the list place by place, which
  needs no number. The fraction could be dropped at little cost.
- The greedy label order is a rule of thumb, not something proven.

None of this is an axiom or a lemma yet. Picking the work up again starts
with saying which parts could become one.

## Cost at scale

The trial ran in a sandbox and cost nothing. If built, it is arithmetic on
272 games with no vendor and no stored data.

| Scale | Money | What binds | Build effort |
| --- | --- | --- | --- |
| Now (one product, 32 teams) | $0. About 0.3 s of one core per team per refresh, under 10 s for all 32 | Nothing | One PR for a crate with tests, one to show it |
| 5x the projects | $0. Nothing is shared with other projects | Nothing | The same |
| 100x the projects | $0 | Nothing | The same |
