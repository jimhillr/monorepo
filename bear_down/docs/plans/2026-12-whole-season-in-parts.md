# Plan: a whole season summed in parts, from before week 1

- Status: a trial, measured 2026-12-30, for Jim's review. Nothing here is a
  proof, no pick changes and nothing on the site reads it
- Asked for by Jim, 2026-12-30: "Lets have fable work on an algorithm that
  would actually do a full week 1 solve just to see if it's feasible or
  possible. Get proper estimates on time and implement some short running
  tests. No need to do a full run right now due to cost. If it is properly a
  divide and conquer type thing we should be able to map/reduce it across
  many workers to get the clock time down even if the computer time is many
  hours."
- Extends: [picks from week one](2026-12-picks-from-week-one.md) and
  [decision 0027](../decisions/0027-a-pick-is-proven-from-stated-axioms.md)
- Code: the trial crate [`whole_sum`](../../whole_sum/src/lib.rs)
- To-do: [close the ties the whole-season sum leaves open](../../issues/whole-sum-2-close-the-open-ties.md)

## Summary

**The question.** Can one team's seed chances be added up over every finish
of a season as it stands before week 1, with the real tiebreakers, nothing
played out at random, and the work cut into parts that many workers do at
once?

**The answer.** Yes for the rules up to conference record, and it is a true
map and reduce. After a second pass on the join it costs about 1,400 to
2,800 core-hours for one team before week 1 (it was 22,000) and 44,000 to
90,000 for all 32. And it is not the whole of the rules: strength of
victory and three smaller cases stay open. Before week 1 they leave about
4.5 points of the Bears' playoff chance unsettled, more than most games
move it, so it would prove about a quarter of the games. From about week 9
on the same sum takes a minute or two.

## How the season splits

A conference is four divisions in two pairs. A division plays every game
against its paired division and only one game a team against each division
of the other pair: 16 such single games in a conference.

1. Once the 16 single games have results, the two pairs share no game.
   Each pair is added up on its own.
2. Once a pair's 16 games between its two divisions have results, its two
   divisions share no game either.
3. The rules never compare two teams of one division with a team of
   another: a tie between divisions takes one team a division. So a
   division needs to show the rest of the league only a short line, such as
   "its winner, on these wins and this conference record" and "its best
   team left, with this many ahead of it", never its whole finish.

A **part** is one way the 16 single games go together with the wins our
team ends on. Before week 1 there are 65,536 ways. Parts share nothing, so
any number of workers can each take some and the results are added
(`Whole::part`, and `Whole::all` for every part).

## What is exact and what stays open

Exact, for ties of any size:

- inside a division: head to head, division record, common games,
  conference record;
- between divisions: head to head (a sweep for three or more) and
  conference record.

Left open, as a best and a worst seed, so the answer is a pair of numbers
the truth lies between:

- common games between divisions;
- strength of victory and every step after it;
- a division whose order the steps above don't settle;
- a second team of a division waiting behind a tie its division's first
  team is in.

A season with a tied game is refused, as in
[the exact tree](../../clinch/src/side/mod.rs).

How much that leaves: the samples in
[picks from week one](2026-12-picks-from-week-one.md) put "real rules up to
conference record" at 80 of 320 team-games before week 1 of 2024, and 4 of
the Bears' 9 before week 1 of 2026. Samples, not proofs. Strength of
victory before week 1 depends on every game of the league at once, and no
way was found to cut it into parts.

## The checks

`cargo test -p bear_down_whole_sum`, under a minute. Each check lists every
finish of the games left open, ranks each with core's trusted
`Standings::seeds`, and asserts for all 16 teams and seeds 1 to 7 that the
truth lies between the sum's two numbers and that the chances add to 1:

- the real last week of 2024;
- 14 games left open from all over the 2024 season, three choices of
  games and three rules for the results of the rest;
- the same with unlikely lines dropped, which may only widen the gap.

Of 224 team and seed chances, 175 to 210 come out exact with real or mixed
results. With every home team winning, all teams tie and none does. A bug
planted in the conference record step failed both checks.

## The join by order

The first join set every line our pair shows against every line the other
pair shows and worked out a seed for each pairing: over 2 billion for 9
wins. But between divisions the rules only ask which team has more wins in
the conference, never how many. So ([`order.rs`](../../whole_sum/src/order.rs)):

- our lines with the same teams, games and order of conference wins are one
  **pattern** (about 16,500 patterns for 220,000 lines);
- for a pattern, the other pair's lines count together when their fronts'
  conference wins fall in the same places among ours (about 7,600 groups
  for 10,900 lines);
- a seed is worked out once for a pattern and a group, and the chances are
  added up first.

That is about 130 million seeds for 9 wins in place of 2.4 billion. The
seed step itself was made about four times quicker (no memory asked for,
head to head as one table read, stop when no wild card can be left). The
answers are the same: a whole team before week 9 agrees to six places.

## Times

All measured on one core, release build, with `whole-sum` (the crate's
program). Chances don't change the time.

| Before | Team | Ways the single games go | A part | One team |
| --- | --- | --- | --- | --- |
| week 1 of 2026 | Bears | 65,536 | about 155 s, two whole parts measured (first join: 690 to 1,350 s) | 1,400 to 2,800 core-hours, estimated |
| week 9 of 2024 | Lions | 64 | | about a minute, measured in full (first join: 237 s) |
| week 13 of 2024 | Lions | 16 | | 0.4 s, measured in full |

A week 1 part is now three pieces of about the same size: the join (64 and
70 s), our pair's sum (44 and 46 s) and the other pair's sum (40 and 43 s).
The two pair sums hang only on how many single games each team of the pair
won, 6,561 cases a pair, so about ten parts share each one.

- **Nothing shared:** 65,536 parts at 155 s, about 2,800 core-hours a
  team, 90,000 for all 32.
- **Pair sums shared:** a worker takes the ten parts with the same sum for
  our pair, and the other pair's sums are worked out once for a conference
  and kept (about 22 GB). About 75 s a part: 1,400 core-hours a team,
  44,000 for all 32.

Two parts of 65,536 is a thin sample; the first join's six parts spread by
a factor of two.

A pick also needs the swing of each of the week's games, which means the
sum again with a game's result fixed, or a second number carried through
it. Not built; guessed at 1.3 to 2 times more, so 57,000 to 88,000
core-hours for all 32 teams with the sums shared. On 1,000 workers of four
cores that is 14 to 22 hours; the Bears alone, 30 to 40 minutes.

## What the open ties leave

Measured on a sample: 24 whole week 1 parts for the Bears of 2026, every
game at even chances so that each part weighs the same.

| Chance of | Least | Most | Open |
| --- | --- | --- | --- |
| the 1 seed | 6.8% | 8.4% | 1.6 points |
| the division | 26.9% | 27.7% | 0.7 points |
| the playoffs | 43.9% | 48.4% | 4.5 points |

(With even chances the true numbers are 6.25%, 25% and 43.75%; the sample
of parts is off by about 3 points, the gap between least and most much
less.)

In a second sample of 12 parts, 8.2% of all finishes have a best and a
worst seed that differ. Under a tenth of that (0.7 points) is our own
division's order; the rest is ties between divisions that go past
conference record, and teams waiting behind them.

Before week 1 a game the Bears aren't in moves their playoff chance by
well under 4.5 points. So until those ties are closed the sum can't say
which side of most games helps. The samples in
[picks from week one](2026-12-picks-from-week-one.md) say the same from
the other side: rules up to conference record prove 80 of 320 team-games,
every step before strength of victory 200 of 320. Common games between
divisions is the step between the two. It could go into this sum, at the
price of lines that carry each team's record against the opponents it
shares, and how many more lines that makes is not measured. Strength of
victory can't: it reads every game of the league at once.

## What would make it cheaper still

- **Fewer seeds.** The seed step is still most of the join. Teams of one
  division are never compared with each other, so patterns could be
  coarser; guessed at under 2 times.
- **Start later.** From week 9 a team takes about a minute.

## Downsides

- It proves less than the name "full solve" promises: nothing past
  conference record between divisions.
- A second way to add up a season next to `clinch/src/side` and
  `clinch/src/swing`. It stays a trial crate until it closes enough ties
  to be worth a proposal
  ([how a change is judged](../../AGENTS.md#changing-how-the-picks-are-made)).
- The week 1 times rest on two whole parts, the open chance on 24.

## Cost at scale

Money here is arithmetic from list prices, not a quote.

- **Now:** nothing runs. The checks add under a minute to a change that
  touches the crate.
- **5x (the Bears alone, once, before week 1):** 1,800 to 2,800
  core-hours with the swings. At about $0.08 a core-hour, the rate the
  threats list was costed at on Cloudflare Containers, $150 to $220, past
  the $10 a month budget.
- **100x (all 32 teams, every week of September):** 57,000 to 88,000
  core-hours a week at first, $4,600 to $7,000 a week. Not something to
  run for an answer that proves a quarter of the games. From week 9 it
  falls inside the weekly run the threats list already plans.
