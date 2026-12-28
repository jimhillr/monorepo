# 0025. A scenario for every magic number, and the Super Bowl as their sum

- Status: Proposed; accepted by Jim's approval of the pull request that
  adds it. Point 4's order for a split game is Jim's, and he chose its two
  lines, "safe" and "in reach" ("Own hands, and 2 results of help"),
  both on 2026-12-26. Point 3 was changed the same day, after his
  approval, to one list of games. Points 1, 2, 3 and 5 and the order in
  point 4 are built ([What is built](#what-is-built)). The rest is in
  `bear_down/issues/scenarios-*.md`
- Date: 2026-12-26
- Changed by: [0027](0027-a-pick-is-proven-from-stated-axioms.md)
  (proposed): one goal, the Super Bowl, replaces the order in point 4 and
  the note in point 3 once it is built
- Retires: [0007](0007-nfc-north-divisional-mode.md) (NFC North mode)
- Builds on: [0024](0024-rules-first-then-ratings-then-odds.md) (rules
  first, and magic numbers). Changes its point 3 (how the rules make a
  pick) and [0002](0002-optimize-super-bowl-odds.md) (the Super Bowl pick
  is the swing in simulated odds)

## Context

Jim, 2026-12-26: "this concept of magic number is super useful when
calculating if a game matters. If an outcome of a game lowers the magic
number for that scenario. Then that's the outcome we want. So maybe each
magic number gets a scenario on the who to root for and then the win super
bowl scenario is an aggregation of all the sub scenarios."

Decision 0024 gave every team magic numbers and let the rules make a pick,
but only by one narrow rule: this week, a game between a rival and a team
that isn't one, root against the rival
([`helps` in `cli/src/clinch/entry.rs`](../../cli/src/clinch/entry.rs)).
That rule leaves out:

- **A game between two rivals.** It "helps either way", so it gets no side
  from the rules and falls back to the odds.
- **The team's own game.** The pick is obvious, but the card doesn't say
  what a win does to each number.
- **A result that moves a tiebreaker and not a record.** A number is one
  higher when the team could lose the tie. A result that settles that tie
  moves the number, and the rule can't see it.
- **Three teams level.** Sometimes a rival's loss hurts: it drops out of a
  three-way tie the team would have won and leaves a two-way tie the team
  loses. The rule would root for that loss anyway.
- **More than one thing at stake.** A result can help the division and
  hurt the No. 1 seed. The rule lists both goals when they agree and says
  nothing when they don't.

The same day Jim chose to lead each goal with the wins the team needs
("2 wins away"), then the magic number against each rival. Both are used
below.

## Decision

### 1. A scenario is one thing a team can clinch

There are three today: a playoff spot, the division and the conference's
No. 1 seed (`Goal` in `clinch/src/field.rs`). Each has a **ledger**,
which is what the page already shows for it:

- its state: clinched, open or out of reach;
- the wins that clinch it whatever anyone else does, or "needs help";
- the magic number against each rival in the way.

Adding a scenario later (the No. 2 seed, a home game as a wild card) is
one more entry in that list, and everything below then applies to it.

### 2. A game counts toward a scenario when a result changes its ledger

For every game left this week and each way it can end, the ledger is
worked out again with that result taken as final. This is the same search
that makes the numbers today, asked one more question
(`Given::allowed` already fixes a game's result).

This decision fixes what a scenario's pick needs: the ledger after each
result of each game. How that ledger is worked out is not fixed here.
Today's search treats strength of victory, strength of schedule and
points as open, so it only sees games with a team in the ledger. Jim
asked the same day for an exact, provable method that follows every
tiebreaker to the end, where a game between two other teams can move a
number. When it lands it replaces the search behind the ledger, and
points 3 and 4 stay as they are.

The two ledgers are compared in this order, and the first difference
decides:

1. State: clinched beats open, open beats out of reach.
2. Wins needed: fewer is better, and any number beats "needs help".
3. The number that holds the scenario back: for the division and the No. 1
   seed the biggest rival number (all have to reach zero), for a playoff
   spot the smallest (one is enough).
4. The sum of the rival numbers.

The result with the better ledger is that scenario's side. If the ledgers
are the same, the game doesn't count toward the scenario. A tie game is
worked out too, so the card can say "a tie counts for half" only when it
is true.

So the rule Jim described, "the outcome that lowers the magic number is
the one we want", is exactly step 3, with steps 1 and 2 above it because
clinching, and needing fewer of the team's own wins, both outrank a lower
number.

What this fixes from the list in Context:

| Case | Today | With scenarios |
| --- | --- | --- |
| Rival against a team that isn't one | Root against the rival | The same, now checked by the search |
| Two rivals play each other | No side from the rules | Root against the one holding the scenario back: with numbers 3 and 2, a loss by the "3" leaves 2 and 2, a loss by the "2" leaves 3 and 1 |
| The team's own game | "Root for the Bears" | The same, plus what it does: "Counts twice against the Lions: 3 down to 1" |
| A result that settles a tiebreaker | Not seen | Counts, because the number moves |
| A rival's loss that hurts in a three-way tie | Rooted for anyway | The number goes up, so the other side is picked |
| A team that needs help | Rivals listed only for a playoff spot | Every scenario has a side, and a result that would put it out of reach says so |

Example, the Bears on 2026-12-26, 12-3 with the Lions and Vikings left to
play. NFC North: 2 wins away, magic number 3 against the Lions and 2
against the Vikings. On records alone (the build would confirm each line):

| Game | Result | NFC North ledger after | Side |
| --- | --- | --- | --- |
| Lions and Giants | Giants win | Lions 3 to 2 | Giants |
| Lions and Giants | Lions win | No change | |
| Bears and Lions | Bears win | 1 win away; Lions 3 to 1, Vikings 2 to 1 | Bears |
| Any AFC game | Either | No change | Doesn't count |

### 3. One list of games, and a note where a scenario disagrees

Jim, 2026-12-26, after approving this record: "Rather than a tab for each
scenario we should just have a single list of games and a small note if
some scenario disagrees with our aggregate result." This point first gave
each scenario a list of its own, picked with the buttons over the games.
That is withdrawn before any of it was built.

Picks has one list. Each game shows the Super Bowl pick from point 4 and,
in words, what it counts toward. Only on a split game does a card get one
more small line, naming the scenario on the other side and why the pick
went against it:

```text
#3  Lions at 49ers
    ROOT FOR THE SAN FRANCISCO 49ERS
    A Lions loss counts toward the NFC North.
    The No. 1 seed says Lions. It needs 3 results of help, so the
    NFC North comes first.
    > Why it matters
```

(A made-up game. The reason is one of point 4's three: more scenarios on
the other side, the higher goal out of reach, or the nearer goal not
safe.)

The **Rank games by** buttons go, all of them:

| Button today | What it becomes |
| --- | --- |
| Bears Super Bowl | The one list |
| Make the playoffs | Nothing to pick: a playoff spot is a scenario in the one list, and its note shows when it disagrees. Before a team's last four games, when there are no scenarios yet, the line a card shows today when a pick costs playoff chances stays |
| NFC North (decision 0007, BEAR-009) | Removed entirely, with no note in its place (Jim, 2026-12-26). Decision 0007 and BEAR-009 are retired when this is built, and the guide file stops carrying the `nfc_north` swing and `nfc_north_divisional` |

Nothing links to a ranking: the choice was never in the address, only in
the tab's `sessionStorage` (`bear_down.ranking`), which the page stops
writing and removes when it finds it. The page also stops telling Bear
Down which ranking a fan opened, so those lines leave
[privacy.toml](../privacy.toml), and the A/B measurement counts a visit
to Picks in place of a ranking opened. Schedule, which follows the same
choice today, shows the same one pick.

### 4. The Super Bowl is the sum of the scenarios

No team clinches the Super Bowl in the regular season. What it can clinch
is each step of the best road there, in this order:

```mermaid
flowchart LR
    accTitle: The road to the Super Bowl, one scenario at a time
    accDescr: A playoff spot comes first, then the division and its home playoff game, then the No. 1 seed with a week off and home field, and then the Super Bowl.
    P[Playoff spot] --> D[Division: a home playoff game]
    D --> S[No. 1 seed: a week off and home field]
    S --> SB[Super Bowl]
```

For each game the Super Bowl pick is made from the scenarios it counts
toward:

| The scenarios say | The Super Bowl pick | The card says |
| --- | --- | --- |
| Nothing: the game counts toward none | From ratings and odds as today, or "doesn't matter" | "Doesn't count toward anything the Bears can clinch", then the estimate behind **Why it matters** |
| One side, from one scenario or several that agree | That side. The estimates can't overturn it | Each scenario and what moves: "Counts toward the NFC North and the No. 1 seed" |
| Both sides: a **split game** | Jim's order, below. Never the estimates | Both sides by name, then which one the pick follows and why (BEAR-004) |

A split game is settled in Jim's order (2026-12-26: "If a pick matches
every scenarios magic number reducing obviously that is the pick. Then I
would do the pick that has the highest count of scenarios ... Then if
there is a tie ... some balance of risk/reward ... Lets err on the
optimistic side"):

1. **Every scenario agrees:** that side (the row above).
2. **More scenarios on one side:** that side.
3. **A tie**, one scenario each way. Call the earlier step on the road the
   nearer goal and the later one the higher goal. Then:
   - the higher goal isn't **in reach**: root for the nearer goal;
   - the nearer goal stays **safe** even if this result goes against it:
     root for the higher goal;
   - otherwise root for the nearer goal. Missing the playoffs ends the
     season, so a team never gives up its hold on them for a better seed.

Jim chose the two lines (2026-12-26). Both come from the ledger, so no
estimate makes a pick:

- **Safe:** after the result, the team still clinches the nearer goal by
  its own wins, whatever anyone else does. Nobody can take it away.
- **In reach:** the higher goal is open and needs at most 2 results from
  other teams on top of the team winning out. On the optimistic side: 2
  is a long shot, 3 or more is treated as gone.

Where the lines fall on the live numbers of 2026-12-26. The first table
is "safe" for a playoff spot before any result, beside two other ways to
draw it. The help column in the second is counted by hand from the
published numbers, not by the search:

| Team | Record, games left | Playoff spot needs | In own hands (chosen) | A game to spare | Our estimate |
| --- | --- | --- | --- | --- | --- |
| Broncos | 11-4, 2 | 1 win | Yes | Yes | 100% |
| Vikings | 10-4, 3 | 1 win | Yes | Yes | 99% |
| Seahawks | 10-5, 2 | 1 win | Yes | Yes | 95% |
| Giants | 8-5, 4 | 2 wins | Yes | Yes | 95% |
| Chiefs | 9-5, 3 | To win out | Yes | No | 97% |
| Bengals | 9-5, 3 | To win out | Yes | No | 96% |
| Steelers | 8-5, 4 | To win out | Yes | No | 82% |
| Patriots | 8-6, 3 | Help | No | No | 78% |
| Browns | 8-6, 3 | Help | No | No | 47% |

A team that has to win out is safe only until a result takes a win's
worth of room away, and then it is not. So the Chiefs would chase the
division today, and stop the moment a result left them needing help.

| Team and higher goal | Biggest number | Help needed | In reach |
| --- | --- | --- | --- |
| Bears, No. 1 seed | 5 against the 49ers, 2 games left | 3: the 49ers lose all 3 | No |
| Lions, No. 1 seed | 5 against the 49ers, 3 games left | 2 of the 49ers' 3 | Yes |
| Vikings, NFC North | 5 against the Lions, 3 games left | 2 of the Lions' 3 | Yes |
| Chiefs, AFC West | 5 against the Broncos, 3 games left | 2: the Broncos lose both | Yes |
| Jaguars, No. 1 seed | 5 against the Bills, 3 games left | 2: the Bills lose both | Yes |

So a Bears fan is never asked to give up the NFC North for the No. 1
seed this year, and a Vikings fan one win from the playoffs roots for
whatever brings the NFC North closer. Reading the published rivals, none
of this week's 12 games left looks split for any team; the build would
say for certain.

The estimates still sit behind **Why it matters**, and when they lean
the other way the card says so in words, as it does today when the rules
and the odds disagree.
Games are ordered on Picks: first those where a result this week clinches
a scenario or puts it out of reach, then the rest that count (playoff
spot, division, No. 1 seed), then the games that count toward nothing, by
the estimate as today.

### 5. What the guide file carries

`clinch.helps` in `rooting.json` is replaced by `clinch.moves`, one entry
for each game this week that counts toward something. Field names are
settled in the first to-do; the shape is:

```json
{
  "id": "2026_17_DET_NYG",
  "root_for": "NYG",
  "decided_by": "rules",
  "line": "A Lions loss counts toward the NFC North.",
  "scenarios": [
    {
      "goal": "division",
      "root_for": "NYG",
      "line": "Lions number 3 down to 2.",
      "if_home_wins": { "value": "1 win away", "rivals": [] },
      "if_away_wins": { "value": "2 wins away", "rivals": [] }
    }
  ]
}
```

`decided_by` is `rules` when the scenarios agree, and on a split game
`most_scenarios`, `reward` (went for the higher goal) or `safety` (kept
the nearer one). `helps` stays for
one release so a page loaded before the change still reads its guide.

It stays out of `bear_down/core` (in the `bear_down/clinch` crate that
decision 0026 makes) for 0024's reason: a
change to core makes a new computation of all the odds, and nothing here
moves an odd.

### 6. Live games read the same entries

Each entry already holds the ledger after either result. While a game is
on, the page shows the entry for the team that is ahead: "If this holds:
Lions number down to 2." That needs no search in the browser, which the
to-do [rules-first-live-games](../../issues/rules-first-live-games.md)
was going to measure and ship in wasm.

What it can't do is add several live games together, because the part of
a number that comes from a tiebreaker doesn't add. The page says what each
game does on its own, and the full picture comes from the computation
that already runs after each final.

### 7. When it starts

With the numbers, at four games left (0024). Before that the last row of
0024's table holds: the same words, picks from ratings and odds. Records
alone could give every game a side from week 1, but in October nearly
every conference game "counts" and the count says nothing about how much,
so starting earlier waits for a measurement (see the first to-do).

## What is built

Point 3, 2026-12-28: Picks is one list, NFC North mode is gone, and the A/B
measurement counts a visit to Picks. The note on a split game is the one the
side's scenarios give, until the picks are proven (0027). Points 1, 2, 4 and
5:

2026-12-27, in [`clinch/src/moves.rs`](../../clinch/src/moves.rs) and the
words in [`cli/src/clinch/moves.rs`](../../cli/src/clinch/moves.rs). Where the
build differs from the points above, and why:

- **A tie is a third result** (Jim, 2026-12-27), and the card says so when
  it does as much: "A Lions loss or a tie counts toward the NFC North."
- **Steps 3 and 4 compare the two teams playing**, not every rival's number.
  Which of several tied teams the search gives the extra one to is
  arbitrary, and over random finishes that made wrong sides. For a goal
  that takes winning out (proven), they compare the losses needed on top.
- **No number is not a far number.** When only one of the two ledgers has
  numbers, they are not compared; a team that has a number, against one
  that has none, is then rooted against, as before.
- **A team's own win is always its side** (Lemma 5 of 0026).
- **A smaller number against a rival makes a side only while that rival is
  in the way.** It makes none for a playoff spot, where one rival is enough
  and each result can leave a number against another one. It makes none
  where the goal needs help and winning out already puts that rival behind
  (the Vikings, for the Bears' No. 1 seed in week 16 of 2026). Checked with
  3,000 random finishes, each played with both results, for the last three
  weeks of six past seasons and week 16 of 2026: these two kinds held 16 of
  the 21 sides that did worse. Without them 5 of 992 do, and none of the 68
  picks made by strength of victory. `exact-4` then proved
  all 5 to depend on other games or to belong on the other side
  ([0026](0026-clinching-answers-carry-proofs.md#which-games-matter-exact-4-2026-12-27)).
- **A side is not a proof.** What a result clinches or puts out of reach is
  proven, and only those lines say so. "Counts toward" is the order above.
- **Strength of victory has a side of its own.** Jim, 2026-12-27: "we
  should be rooting for any team we beat that the niners didn't". When a
  finish shows that a goal can come down to it against a rival, a game with
  no team left in that race goes to the result that raises the team's
  against the rival's in every finish that has them level
  ([`strength.rs`](../../clinch/src/strength.rs)). Such games come after the
  ones that count toward a number, and never outvote one: on Commanders at
  Vikings the pick is the Commanders and the note names the tiebreaker.
- **Results are played out from three games left.** With four left the side
  comes from the numbers as they stand. All 32 teams together take about 6
  seconds before week 16's Sunday of 2026 and up to 24 in the weeks tried,
  on one core; with four games left it was up to 104.

## Alternatives

- **Keep the one rule and add cases** (two rivals, own game). Less work
  now, but every case is a new rule to get wrong, and it can never see a
  tiebreaker or a three-way tie. Working the ledger out again covers all
  of them with the code that is already tested.
- **Split games go to the nearest goal, always.** Rules only and one
  line to explain, and Jim's first choice on the card. It never goes for
  the bigger prize: a team one result from a playoff spot with three
  games to get it would root for its division rival to win. His rule in
  point 4 replaced it the same day.
- **Split games go to the estimates.** The simulated Super Bowl odds
  already weigh every seed, but a lean that isn't firm becomes "too close
  to call" on a game the rules say counts, which 0024 ruled out, and it
  puts the odds back in charge of a pick.
- **Measure "safe" and "in reach" with the estimates** (a playoff chance
  of 90% or more is safe; a 10% chance of the higher goal is in reach).
  Closer to how a fan talks about risk, and more forgiving for a team
  that has to win out. But we publish no chance of the division or the
  No. 1 seed today, so it needs new odds from `bear_down/core`, and the
  pick would turn on a number with noise in it. The table in point 4
  shows both. Jim chose the lines from the ledger.
- **Weigh the scenarios by fixed points** (say 4 for a playoff spot, 2 for
  the division, 1 for the seed) and add them up. It looks like rules but
  the weights would be our guess, shown as if it were a fact.
- **Elimination numbers** beside magic numbers for a team that is behind.
  They move the same way (a rival's win raises one and lowers the other),
  so they would add a second number to explain and change no pick.
  "Would put the NFC North out of reach" already comes from the state.

## How we will know it is right

Nothing below has been run; each is part of a to-do.

- **Never wrong about what is certain.** "Clinches" and "out of reach"
  after a result come from the same search as today, with the same rule:
  what it can't settle counts as open. The check from 0024 (random
  finishes of the last five weeks of 2004 to 2026) is run again with each
  result fixed.
- **The same answer a week later.** For every real result in those weeks,
  the ledger promised for it has to match the ledger worked out fresh once
  the game is final, when no other game that week touched the scenario.
- **A side is really the better side.** Over random finishes of those
  weeks, count how often the team reached the scenario with the result we
  rooted for and with the other. A side that does worse is a bug. The
  count is reported in the pull request.
- **How often games split**, how each split was settled (most scenarios,
  reward or safety), and how often a team that went for the reward then
  missed the nearer goal. Also how often two higher goals outvote a
  playoff spot that isn't safe, which Jim's order allows. The counts go
  to Jim before the Super Bowl pick is built, so the two lines can be
  moved with numbers in hand.

## Cost at scale

Today the numbers take under 3 seconds for all 32 teams, about 12 on the
slowest week checked. Working the ledger out again for a game's two or
three results, for up to 13 games a week in the team's conference and
three scenarios, could be 10 to 25 times that if done plainly: from half
a minute to a few minutes in the site build and after each final. With
today's search only games with a team in a scenario's ledger need it,
which should keep it near a minute; an exact method that follows every
tiebreaker would have its own cost, set out in its own design. This is an estimate; the first to-do measures it and sets
a limit before anything else is built. A fan's page reads about 2 KB
more.

| Scale | Extra money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1,000 MAU) | $0 | Build and odds computation time, about a minute more | About five small PRs, one for each to-do |
| 5x (5,000 MAU) | $0 | The same: the work doesn't grow with fans | None |
| 100x (100,000 MAU) | $0 | The same; static files are free to serve | None |

## Downsides

- **More to compute.** See above; if it can't be kept near a minute, the
  team's own conference rivals come first and the rest wait for a final.
- **A pick can change from one day to the next for a reason that is hard
  to say in a line**, such as a tiebreaker settling. The card names the
  tiebreaker (BEAR-006) or says "the numbers moved" and no more.
- **Going for the reward can cost the nearer goal.** That is the point of
  erring on the optimistic side, and "safe" bounds it: the team can
  still get there by its own wins. It is not a promise that it will.
- **"Safe" and "in reach" are our lines, not the league's.** They are
  rules a fan can check, but where to draw them is a judgment.
- **No way to see one scenario on its own.** A fan who only cares about
  the division reads it off the words on each card. The clinch section
  at the top still lists each scenario's numbers.
- **NFC North mode is gone.** A fan who used that button has nothing in
  its place. Jim chose this over keeping it as a note.
- **Nothing new before the last four games.** Most of a season still runs
  on ratings and odds.
