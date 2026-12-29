# Plan: a team's biggest threats, in one list

- Status: proposed 2026-12-29, for Jim's review. Jim chose the measure the
  same day ("Yes, write it up"). Nothing is built
- Asked for by Jim, 2026-12-29: "A list of biggest threats would actually be a
  cool thing to have in the site for users to provide feedback on as well!"
  And: "it is complicated because there are threats to wildcard, threats to
  division and threats to #1 seed. I think we can reconcile this all into one
  list but there is nuance on how we do it."
- Extends: [decision 0027](../decisions/0027-a-pick-is-proven-from-stated-axioms.md)
  and [threats by seed](2026-12-picks-from-week-one.md#threats-by-seed)
- To-dos: [the rows](../../issues/threats-1-a-row-for-each-rival.md), then
  [the list on the site](../../issues/threats-2-the-list-on-the-site.md)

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
title chance:

| Line | Worth | Kind |
| --- | --- | --- |
| The 1 seed over the 2 seed | 8.3 | The 1 seed |
| 2 over 3 | 1.1 | The 1 seed |
| 3 over 4 | 0.8 | The 1 seed |
| 4 over 5, the division | 1.5 | The division |
| 5 over 6 | 0.4 | A wild card |
| 6 over 7 | 0.3 | A wild card |
| 7 over out, the playoffs | 3.9 | A wild card |

A team's title chance is the sum, over the seven lines, of the line's worth
times the chance of ending on the good side of it. So a threat at any line
comes out in the same points, and how the 1 seed weighs against a wild card is
worked out from the bracket. No weight is ours.

The three kinds are only a way to group the seven lines for a fan. "The
1 seed" is the three lines among division winners, where the first carries
8.3 of the 10.2 points. "A wild card" is the three lines below the division,
where making the playoffs carries 3.9 of the 4.6.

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
- **What it costs to run.** Each game is added up once more for each of its
  two teams being the one next to us. The to-do measures it. The plan for
  all teams stays at most 10 minutes a week.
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

From `bear_down swings --week 1` for the Bears in 2026, one game each, so one
term of each row and not the row. Estimates. Only the rivals who played a team
of the other conference, where the whole swing is the rival's part:

| Rival | This game, points | The 1 seed | The division | A wild card |
| --- | --- | --- | --- | --- |
| Seahawks | 0.158 | 0.109 | 0 | 0.049 |
| Lions | 0.156 | 0.033 | 0.062 | 0.061 |
| Falcons | 0.078 | 0.039 | 0 | 0.039 |
| Buccaneers | 0.069 | 0.030 | 0 | 0.038 |
| Cardinals | 0.021 | 0.003 | 0 | 0.019 |

The other four games had two rivals in them, and say only the difference:
Eagles over Commanders by 0.053, Cowboys over Giants by 0.042, Packers over
Vikings by 0.018 and 49ers over Rams by 0.007. Their rows need the first
to-do.

## What a fan sees

One list for the fan's team, biggest threat first. Each row is short: the
rival, its total, a bar in three parts, and this week's game with the side we
want. The numbers behind a row are one tap away. Below the list, a "Disagree?
Tell us why" box asks which rival is too high or too low, and why.

Jim sees a picture before the page is built. Where it goes, how many rivals
show before a tap and the words are settled with that picture.

## Steps

1. [The rows](../../issues/threats-1-a-row-for-each-rival.md): the parts of
   each game in `swing`, a `bear_down threats` command that prints the rows,
   the check against the swings, and the cost.
2. [The list on the site](../../issues/threats-2-the-list-on-the-site.md):
   a picture for Jim, the requirement, the page and the feedback box.

## Cost at scale

It runs with the swings, and the work doesn't grow with fans.

| Scale | Extra money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0 | Computation time: a rough guess, not measured, is three times the swings' work, inside the 10 minutes a week for all teams | Two pull requests, one for each to-do |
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
