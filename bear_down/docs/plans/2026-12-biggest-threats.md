# Plan: a team's biggest threats, in one list

- Status: proposed 2026-12-29, for Jim's review. Jim chose the measure the
  same day ("Yes, write it up") and approved the plan. Step 1, the rows, is
  built (2026-12-30), and so is step 2, the list on the site, as the
  Threats place (BEAR-030, 2026-12-30). Jim saw three pictures and chose
  a page of its own, open in full, over a closed line on Picks
- Asked for by Jim, 2026-12-29: "A list of biggest threats would actually be a
  cool thing to have in the site for users to provide feedback on as well!"
  And: "it is complicated because there are threats to wildcard, threats to
  division and threats to #1 seed. I think we can reconcile this all into one
  list but there is nuance on how we do it."
- Extends: [decision 0027](../decisions/0027-a-pick-is-proven-from-stated-axioms.md)
  and [threats by seed](2026-12-picks-from-week-one.md#threats-by-seed)
- To-dos: [the rows for every team in the time a week allows](../../issues/threats-3-rows-for-every-team-in-ten-minutes.md),
  [the list between deploys](../../issues/threats-between-deploys.md) and
  [the list for the picked week](../../issues/threats-for-the-picked-week.md)

## Summary

A rival's threat is **what its wins from here on cost us, in points of title
chance**. That one number puts a threat to the 1 seed, to the division and to
a wild card in the same unit, so they go in one list. Each row also says how
much of it is each of the three.

It is a way to read what the method already adds up. It adds no axiom, no
rule and no weight, and it changes no pick
([how a change is judged](../../AGENTS.md#changing-how-the-picks-are-made)).

## One unit for three kinds of threat

The bracket (axiom 1) says what each seed is worth, so it says what each line
between two seeds is worth. With the home team winning 57.1%, in points of
title chance (`swing::worths` works them out):

| Line | Worth | Kind |
| --- | --- | --- |
| The 1 seed over the 2 seed | 8.3 | The 1 seed |
| 2 over 3 | 1.1 | The 1 seed |
| 3 over 4 | 0.7 | The 1 seed |
| 4 over 5, the division | 1.5 | The division |
| 5 over 6 | 0.4 | A wild card |
| 6 over 7 | 0.2 | A wild card |
| 7 over out, the playoffs | 4.0 | A wild card |

A team's title chance is the sum, over the seven lines, of the line's worth
times the chance of ending on the good side of it. So a threat at any line
comes out in the same points, and how the 1 seed weighs against a wild card is
worked out from the bracket. No weight is ours.

The three kinds are only a way to group the seven lines for a fan. "The
1 seed" is the three lines among division winners, where the first carries
8.3 of the 10.2 points. "A wild card" is the three lines below the division,
where making the playoffs carries 4.0 of the 4.6.

## A rival's row

Take a game left between a rival and another team, not one of ours. The
method already works out its swing: what the result does to our chance of each
seed, and so to our chance at each line.

By [the lemma](2026-12-picks-from-week-one.md#a-game-counts-only-where-a-team-ends-next-to-ours),
the game moves our seed only in a close finish: one of its two teams is in our
conference and, this game left out, ends level with us or one win short. Call
that ending **next to us**. So the finishes that count for a game come in
three kinds, and nothing is left over:

1. only the rival ends next to us;
2. only the other team does;
3. both do.

**The rival's part of the game** is what its win costs us, rather than its
loss, over the finishes of kind 1. The other team's part is the same over
kind 2. Kind 3 belongs to neither of them: it is **the game between them**.
For a game with home team `H` and away team `A`:

> swing of the game (home win less away win) = `A`'s part - `H`'s part + the
> game between them

This holds line by line, as far as every step before strength of victory
goes. When the other team is in the other conference it never ends next to
us, so the whole swing is the rival's part.

**A rival's row is the sum of its parts over its games left**, other than
against us. It has one cell for each line, and the row's total is the cells
times the lines' worths, added up.

Why this and not a made-up extra win:

- **Every term is a real game.** Nothing is supposed that the schedule
  doesn't hold, and the row can be checked against the swings the method
  already prints, game by game, with the equation above.
- **Two rivals who play each other each keep a row.** The swing of Packers at
  Vikings only says which of the two is the bigger threat. Their parts say
  how big each one is.
- **It is the same in every week and for every team**, and it has no week
  number in it. A rival that can no longer end next to us has a row of
  zeros. A rival with no games left has no row.

In a sentence a fan can be told: "The Lions' games from here on are worth 0.9
points of the Bears' title chance, most of it for the division."

## What it is in the method's own terms

**Already there.** The grid of rivals by lines is what the tables add up
([threats by seed](2026-12-picks-from-week-one.md#threats-by-seed)), and the
split into three kinds of finish is the lemma's own. So, judged as a whole:

- **Picks.** None changes. The score of
  [0030](../decisions/0030-picks-have-versions-and-a-score.md) is the same
  before and after, and the version doesn't move.
- **What it replaces.** Nothing in the method. On the site it is the first
  thing that explains a pick by a team and not by a game.
- **What it costs to run.** Each game between two teams of our conference
  is added up again for each of the two being next to us: about 2.6 times
  the work of its swing alone. But a row is a sum over every game left, not
  over a week's games, so early in a season it is far more than a week's
  swings. [What the build found](#what-the-build-found) has the times: over
  the 10 minutes a week for all teams until about the middle of a season.
- **Does it help as a whole?** Not the picks. It helps a fan see why the
  picks are what they are, and it gives fans one more thing to disagree
  with in a way we can check.

Nothing is played out at random, and the same results give the same list.

## The nuance

1. **A division rival is a threat three ways at once.** Losing the division
   also costs the lines above it, and the rival is in the wild card race too.
   The row shows all three, and the total needs no rule for it.
2. **A row can hurt at one line and help at another.** A rival that wins its
   division leaves the wild card race, which can help us there. The total is
   the net, and the row shows both.
3. **A rival's win can help us.** The tiebreakers aren't one-way: a third
   team joining a tie can change who wins it. A cell can be below zero, and
   it is shown as it is.
4. **Our own games aren't in a row.** The games we play against a rival are
   ours to win. They are on Picks already.
5. **The list shrinks by itself.** Fewer games left, and fewer rivals who
   can end next to us, mean smaller rows. In the last week a row is one
   game.
6. **It is an estimate until the tables are a proof.** See the next section.

## An estimate, and what Jim is asked

The rows come from the tables of `bear_down_clinch::swing`, which aren't a
proof yet: a tie that gets past conference record counts as a coin toss, and
strength of victory is left out. [Decision 0028](../decisions/0028-only-what-can-be-checked.md)
says an estimate leaves the app.

Jim was offered the list with its ranks marked as estimates, and said yes
(2026-12-29). So this plan takes it that way, as one stated exception to
0028, point 1:

- the list says "An estimate, not a proof" and what it rests on, in the
  words of `swing::BASIS`, wherever it is shown;
- no side and no clinching answer rests on it;
- the label goes when
  [the tables are a proof](../../issues/provable-7-exact-tables-from-week-1.md),
  and in the weeks the exact tree reaches, the rows come from the tree and
  carry no label.

**Approving this plan approves that exception.** If Jim would rather hold
0028 as it is, the first to-do is still built, and the second waits for the
tables.

## What week 1 looked like

From `bear_down threats --team CHI --week 1` for 2026: every rival's row
before a game was played, in points of title chance. Estimates.

| Rival | Total | The 1 seed | The division | A wild card | Its week 1 game |
| --- | --- | --- | --- | --- | --- |
| Lions | 2.77 | 0.80 | 0.83 | 1.15 | 0.157 |
| Packers | 2.54 | 0.72 | 0.74 | 1.07 | 0.180 |
| Vikings | 2.53 | 0.71 | 0.74 | 1.08 | 0.165 |
| Seahawks | 2.21 | 1.58 | 0 | 0.64 | 0.158 |
| 49ers | 2.16 | 1.29 | 0 | 0.87 | 0.121 |
| Rams | 2.05 | 1.14 | 0 | 0.91 | 0.114 |
| Eagles | 1.49 | 1.09 | 0 | 0.41 | 0.090 |
| Cowboys | 1.03 | 0.47 | 0 | 0.57 | 0.068 |
| Falcons | 1.01 | 0.53 | 0 | 0.48 | 0.078 |
| Buccaneers | 0.90 | 0.43 | 0 | 0.46 | 0.068 |
| Panthers | 0.89 | 0.43 | 0 | 0.47 | It played the Bears |
| Saints | 0.72 | 0.29 | 0 | 0.43 | 0.040 |
| Commanders | 0.59 | 0.19 | 0 | 0.40 | 0.037 |
| Giants | 0.49 | 0.14 | 0 | 0.35 | 0.027 |
| Cardinals | 0.34 | 0.05 | 0 | 0.29 | 0.022 |

The three division rivals come first, and they are a threat three ways at
once. After them the order is last season's: the Seahawks, 49ers and Rams
are mostly a threat to the 1 seed, and the weakest teams almost only to a
wild card. The Bears' own title chance on the same tables was 3.9 points
at the time, so the rows are large beside it: before week 1 every rival is
a threat, as the downsides say.

## What the build found

Built 2026-12-30 as `swing::rows` (`clinch/src/swing/rivals.rs`).

- **The split holds exactly.** Listed over every finish of made-up seasons
  with eight games left, for all 32 teams, a finish with neither team next
  to ours moves no line at all, and the three parts are the listed sums to
  twelve decimal places. So the plan's equation is the lemma, not a
  rounding.
- **How it is added up.** A team of the game ends next to ours when it
  wins the game and ends level or one win ahead, or loses it and ends level
  or one win short. A division's table can keep only those finishes of one
  of its teams. That gives the game's swing over the finishes where that
  team is next to ours, and the three parts follow from the two such sums
  and the swing. No new table, and the tables' other sums are unchanged.
- **The lines' worths** in the table above were rounded by hand in the
  first draft. Worked out, three of them moved by 0.1.
- **The time is the plan's weak point.** For the Bears, on four cores:
  18 minutes 54 seconds before week 1 of 2026, 32 seconds before week 9 and
  2 seconds before week 16. The guess of three times the swings' work was
  right for one game (about 2.6 times, by count), but a row needs every game left:
  159 of them before week 1, not the ten or so of a week. Nearly all the
  time goes to building a division's table again for each game in it, about
  3 seconds each on four cores. All 32 teams weren't run: at 32 times one
  team that is about 10 hours before week 1, 17 minutes before week 9 and a
  minute before week 16. So the list fits the 10 minutes a week for all
  teams from about the middle of a season on, and not before. The
  [third to-do](../../issues/threats-3-rows-for-every-team-in-ten-minutes.md)
  is to close that gap: a conference's teams can share the tables, a table
  can be built for the one place it is read from, and a rival's games in
  the same part of the table can be added up together.

## What a fan sees

One list for the fan's team, biggest threat first. Each row is short: the
rival, its total, a bar in three parts, and this week's game with the side we
want. The numbers behind a row are one tap away. Below the list, a "Disagree?
Tell us why" box asks which rival is too high or too low, and why.

Jim saw three pictures on 2026-12-30 before any page changed, and chose
"Give it its own Threats page": Picks stays as it is, and the list is a
place of its own in the menu, second, open in full.

What was built (BEAR-030):

- **Where.** `/threats`, a place of the app like Schedule, prerendered for
  the Bears. Each team's rows are a static file, `/threats/<team>.json`,
  which `bear_down threats --site` writes at the deploy. They aren't in
  the guide, so the odds and the picks are untouched.
- **When.** All 32 teams, on four cores, 2026: 3 minutes 9 seconds before
  week 13, 1 minute 37 before week 15, 35 seconds before week 17. So the
  list is open with six weeks of the regular season left or fewer, and
  before that the place says after which week it opens. That is a limit
  of time and not a rule of the method: the rows are the same sum in any
  week, and [threats-3](../../issues/threats-3-rows-for-every-team-in-ten-minutes.md)
  moves the opening back toward week 1.
- **A row.** The rival, the total to one decimal, the bar in three parts
  drawn to the list's biggest row, and the rival's game of the week. The
  side named there is the game's pick, the one Schedule shows, and not
  the row's sign, so the list never gives a second pick. A tap opens a
  sentence and the parts to two decimals.
- **Small rows.** Rivals under 0.05 points are counted in one line. Late
  in a season that is most of them: before week 17 the Bears have two
  rivals above it.
- **The team's own game.** The rival a team plays this week often has a
  row near zero, since the game that counts is the team's own (nuance 4).
  The place says that game is on Picks.
- **What it never says.** That no other game can move the seed: the rows
  leave out strength of victory.
- **The estimate.** The words of `swing::BASIS` stand above the first
  number: the one exception to decision 0028 that came with this plan.
- **Disagree.** The shared feedback form with a topic of its own. It sends
  the team, the week and the order shown, and no id.
- **Between deploys** the list stays as it was, and it doesn't follow the
  week bar yet. Both are to-dos.

## Steps

1. The rows: the parts of each game in `swing` (`swing::rows`), a
   `bear_down threats` command that prints the rows, the check against the
   swings and against every finish, and the cost. Done 2026-12-30.
2. The list on the site: a picture for Jim, the requirement (BEAR-030),
   the Threats place and the feedback box. Done 2026-12-30.
3. [The rows for every team in the time a week allows](../../issues/threats-3-rows-for-every-team-in-ten-minutes.md):
   before the list is worked out for all 32 teams in the first half of a
   season.

## Cost at scale

It runs with the swings, and the work doesn't grow with fans.

| Scale | Extra money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0 | Computation time. Measured for the Bears on four cores: 19 minutes before week 1, 32 seconds before week 9, 2 seconds before week 16. All 32 teams, at 32 times that, are inside the 10 minutes a week only from about the middle of a season | Three pull requests, one for each to-do |
| 5x | $0 | The same | None |
| 100x | $0 | The same | None |

The feedback box uses the feedback service Bear Down already runs, so it adds
rows there and nothing else.

## Downsides

- **A second number beside the picks.** A fan may read the list as a pick.
  The page says a pick is a side in a game, and the list is why.
- **Estimates on a site that shows only what can be checked**, until the
  tables are a proof.
- **Rows are sums of single games.** Each term takes every other game by the
  curve, so a row isn't what would happen if the rival won them all. The page
  doesn't say it is.
- **Early in a season the rows are close together.** Before week 1 every
  rival is a threat, and the order says less than it does in December.
