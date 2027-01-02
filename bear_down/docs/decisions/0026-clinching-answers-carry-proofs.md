# 0026. Every clinching answer carries a proof that a small checker verifies

- Status: Accepted (Jim approved the pull request that added it). The
  first two build steps are done, see [What is built](#what-is-built). The rest
  of the work is in `bear_down/issues/exact-*.md`
- Date: 2026-12-26
- Changed by: [0027](0027-a-pick-is-proven-from-stated-axioms.md)
  (proposed): what happens to a game whose answer is "it depends" (points 1
  and 9)
- Builds on: [0024](0024-rules-first-then-ratings-then-odds.md) (rules
  first, and magic numbers) and
  [0025](0025-a-scenario-for-every-magic-number.md) (a scenario for every
  magic number), which decides how a pick is made. This one decides how the facts behind
  a pick are worked out and proven. Changes
  [0005](0005-tiebreakers.md) (the steps after strength of schedule) and
  narrows [0003](0003-own-monte-carlo-simulator.md) (what the simulator is
  still for)

## Context

Jim, 2026-12-26: "We may need to design a divide and conquer algorithm on
this basis to help understand tie breakers, because a game not involving
our team or the direct competition in the magic number might affect a tie
breaker. For example, strength of schedule eventually comes into play so
some game that improves the lion SoS but reduces the bears may affect the
magic number indirectly. Have fable think through a full fledged provable
algorithm for this and then implement it with verifiable proofs around it
to guarantee it's output is accurate. I think if we do this right, we may
not need a monte Carlo at all? Some of the tie breakers go really deep
like points scores i think... So in some super obscure way I think every
game matters however unlikely the scenario comes to pass."

The search as it stood when this was written (then in `cli/src/clinch/`,
now [`clinch/src/`](../../clinch/src/lib.rs)) is
careful and has never been caught wrong (0024: 731,080 claims checked),
but it stops short of that:

- Strength of victory and strength of schedule count as "unsettled" while
  any game is left, so a game between two other teams can never move a
  number, and the league can announce a clinch before the page does.
- It gives up after 20,000 positions, runs only with four or fewer games
  left, and sees a three-team tie only as "one more on the number".
- Nothing uses points, the steps after strength of schedule.
- Its answers are trusted because random finishes never contradicted
  them. A sample can miss the one finish that matters.

## Decision

### 1. What is being answered

A **finish** is one result (home win, away win or tie) for every game
left. For a team and a goal (a playoff spot, the division, the No. 1
seed), the NFL's procedure gives every finish one of three **values**:

- **In**: the team reaches the goal.
- **Out**: it doesn't.
- **Open**: it comes down to points or a coin toss, which no list of
  results settles.

Every fact the site states about clinching is a claim about all finishes
or about some finish:

| Claim | Means |
| --- | --- |
| Clinched | Every finish is In |
| Out of reach | Every finish is Out |
| This game decides it | Two finishes that differ only in this game, one In and one Out |
| This game can't matter | No two finishes that differ only in this game have different values |
| This side never hurts | No finish does worse with this side winning than with the other (In beats Open beats Out) |
| Wins needed, magic numbers | "Every finish in which the team wins this many, or this rival loses this many, is In", and one fewer isn't enough |

"Root for this side" is certain when the side never hurts and the game
decides it in some finish. When each side is the one needed in some
finish the game is **mixed**; the rules say so, and decision 0025's order
makes the pick.

Every question therefore ends in one of three answers, and the page and
the guide file never blur them:

- **Yes, proven**: a tree that covers every finish.
- **It depends, proven**: finishes that go opposite ways. A mixed game
  carries four, a pair where the home side is the one needed and a pair
  where the away side is. This is an exact answer, not a gap.
- **Ran out of time**: the search stopped before it found either. It
  carries no certificate and says so. It is the only answer that could
  change with more time, and how often it happens is measured week by
  week (point 11).

A ledger that moves when a result is fixed (0025, point 2) proves the game
decides something, since the two sets of finishes then differ. The reverse
doesn't hold: a game can decide a finish without moving this week's
numbers. So the claims above are the complete answer to "does this game
matter", and the ledger is how it is put into words.

### 2. Divide: a goal is decided at one of five depths

Each tiebreaker step reads only some of the season. Sorting the steps by
what they read splits the question into five parts, and each part has its
own exact method.

| Depth | Steps | What they read | Games that can matter | How it is answered |
| --- | --- | --- | --- | --- |
| 1. Records | Won, lost, tied | Each team's own results | The team's, and those of teams that can still end on its record | Bounds on each record; for first place, a flow (point 4) |
| 2. Rows | Head-to-head, division, common games, conference | The tied teams' own games | The same games as depth 1 | A search over those games only |
| 3. Strength | Strength of victory, then of schedule | The records of the tied teams' opponents | Depth 1's, and games of the few teams the tied teams didn't both play | No search: a sum with one independent term for each game (Lemma 3) |
| 4. Points | Points rankings in the conference and the league, net points, net touchdowns | Every score | Every game | Open until the games are final (Lemma 4) |
| 5. Coin toss | | Nothing | None | Always Open |

Half wins make the counting exact: a win is 2, a tie 1, and every game
hands out exactly 2. In what follows, a team is **apart** from ours when
its best possible record is below our worst or its worst is above our
best, over the finishes being considered. Every other team in the pool is
**near**.

### 3. The facts the method rests on

Each lemma is proven here in words, and each becomes a test (point 6).

**Lemma 1, records come first.** A team apart from ours finishes on the
same side of it in every finish, whatever the tiebreakers say.

*Proof.* Seeding sorts by record first and breaks ties only among teams on
the same record. An apart team is never on our record. ∎

**Lemma 2, depth 2 is local.** Fix every game that our team and the near
teams play. Then through conference record the value is the same in every
finish of the other games.

*Proof.* By Lemma 1 the apart teams above us are the same in every
finish. A division with a team above us has its winner above us, so the
number of those teams that need a wild card is the count above us less the
number of such divisions, which is fixed. Everything else is decided
among teams on our record, which are near teams. Head-to-head, division,
common-games and conference records count only games that a tied team
played, and all of those are fixed. ∎

**Lemma 3, strength margins are sums.** Let A and B be level on record
with all their own games fixed, and say every team plays the same number
of games. For each other team T let `c(T)` be the times A plays T less the
times B plays T. Then A's strength of schedule beats B's exactly when
`M`, the sum of `c(T)` times T's half wins, is above zero. A game left
between P and Q adds `2c(P)`, `c(P) + c(Q)` or `2c(Q)` to `M`, and
touches no other term. Strength of victory is the same with "beat"
in place of "plays"; when the two teams have a different number of wins
(one has ties), each side is first multiplied by the other's wins, and
it is still such a sum.

*Proof.* Strength of schedule is the opponents' half wins over the
opponents' games, counted once for each game. Both teams have the same
number of opponents and games, so the larger numerator wins, and the
difference of the numerators is `M` plus (times A plays B) times (B's
half wins less A's), which is zero because they are level. Each team's
half wins is a sum over its games. ∎

Three things follow:

- **The exact range of a margin needs no search.** Its highest value takes
  the larger of `2c(P)` and `2c(Q)` in each game, its lowest the smaller.
  If the range stays on one side of zero, the tie is settled in every
  finish.
- **What one gains the other loses.** A game between two teams with the
  same `c` moves nothing. That covers every game between two teams that A
  and B both played, and every game between two teams neither played.
- **Only a few teams count.** Two division rivals share 14 of 17 games.
  The Bears' and Lions' 2026 schedules differ in six teams: the Jaguars,
  Eagles and Seahawks for the Bears, the Cardinals, Giants and Titans for
  the Lions.

That is Jim's example, made exact. A Giants win over the Cowboys raises
the Lions' strength of schedule and leaves the Bears' alone. Eagles at
Giants in week 18 moves both at once, so it counts double. Chiefs at
Chargers can't move it at all. In the week 15 snapshot kept in the tests,
17 of the 48 games left could move the Bears and Lions strength of
schedule margin and 31 could not. A trial run on 200,000 random finishes
of that snapshot matched the formula every time.

**Lemma 4, at the points steps every game matters.** The next steps rank
the tied teams by points scored and allowed, first among conference
teams and then among all 32. Every score in the league enters that last
ranking. So no game can be proven irrelevant at depth 4, and Jim is right
that in some obscure way every game matters.

Scores have no upper limit, so their finishes can't be listed. What can be
proven is which finishes get that far. The answer for those is Open, and
the page can say "would come down to points" in place of a guess. Once
every game that feeds a tie is final, the points steps are ordinary
arithmetic.

**Lemma 5, a team's own better result never hurts.** Take any finish
and change one of our team's games to a better result for it (a loss to
a tie or a win, a tie to a win). Its value for every goal stays the
same or goes up. This holds for any schedule and any number of games
left, so a team's own games never need a branch: for "clinched" they
are set to losses, for "out of reach" to wins.

*Proof.* Say our team ended on `m` half wins and now ends on `m + k`.
Its opponent drops by `k` and no other record changes. A team ahead of
ours after the change is on `m + k` or more, so it was on more than `m`
before, ahead of ours on record alone.

- *Division.* If ours won it before, no division rival was on more than
  `m`, so none is on `m + k` now, and ours wins it outright.
- *No. 1 seed.* A division winner ahead of ours now was on more than `m`
  before. Its division's winner then was on at least as much, so a
  winner was ahead of ours before, and ours was not the No. 1 seed.
  The No. 3 and No. 2 seeds follow the same way: each division with a
  winner ahead of ours now had one before, so no more are ahead.
- *Playoff spot.* Let `A` be the teams that are not division winners now
  and are on `m + k` or more. Each was ahead of ours before. One that
  was a division winner before has lost its division to a team that was
  on more than `m` before, was not a winner then, and is not in `A`.
  Pairing each such team with that new winner shows `A` is no bigger
  than the count of non-winners ahead of ours before. If ours was in
  before, that count was under the number of wild cards, so it is in
  now.

A finish that was Open before is In after by the same counting, since
the tie it hung on is now behind our team. ∎

A trial against the standings code agrees: on 300 random whole seasons
of the 2026 schedule, every game was changed each way for both of its
teams and all three goals, 489,600 checks, and none went against the
lemma.

**Lemma 6, what a game can touch.** For a tie among a group of teams, a
game with no tied team in it can only move strength of victory and
strength of schedule, which Lemma 3 handles without a branch. A game
with exactly one tied team in it can't move head-to-head. A game against
a team outside the division can't move division record, and one against
the other conference can't move conference record.

*Proof.* Each step counts only the games its name says. ∎

**Not a lemma: "a rival's loss never hurts".** It is the natural next
guess, and it is false. The same trial found it failing in 68 of 316,800
checks for a division title, and for a playoff spot a conference team's
loss hurt in about 1 check in 130. One of them: the Rams, Seahawks and
49ers all finish 8-6-3. The Rams win the three-way tie on head-to-head.
Change one 49ers win, over the Falcons, to a loss: the 49ers drop out of
the tie, the Rams and Seahawks are compared alone, and the Seahawks win
on division record, 4-2 against 2-2-2. The Rams lose the division
because a rival lost. So which teams are in a tie can turn a result
around, and no lemma of that kind can exist. This is the one place the
method has to branch.

**Theorem A, which games can matter.** For a team and a goal, sort each
game left into the first class that fits:

1. **Record game**: our team or a near team plays in it.
2. **Strength game**: one of its teams is an opponent of our team or of
   a near team.
3. **Points-only game**: neither.

A points-only game's result can't change the value of any finish. A
strength game's result can change it only through strength of victory or
strength of schedule.

*Proof.* By Lemma 2, through depth 2 the value reads only record games.
By Lemma 3, depth 3 reads the records of the tied teams' opponents, and a
game changes a record only if that team plays in it. ∎

The classes come straight from the schedule and the standings, so the
page can say for every game why it does or doesn't count, before any
search runs.

### 4. Conquer: a lemma first, a branch only where none applies

The method is a proof, not a simulation. It never lists finishes. At
each step it takes the first rule that applies, and it branches on a
game only when no rule settles it:

1. **Our team's own games** take one step each (Lemma 5).
2. **Teams apart from ours** are counted and set aside (Lemma 1).
3. **Games that can't matter** are skipped whatever their result
   (Theorem A).
4. **Games with no near team in them** are never branched on. They enter
   as one term each in a sum (Lemma 3).
5. **First place on records** is settled by bounds and by a flow: whether
   a team can still finish level with or ahead of every rival is a
   maximum-flow problem (Schwartz, 1966), answered in milliseconds in
   September as in December. When it can't, the flow hands back a group
   of rivals whose own games guarantee that one of them finishes ahead,
   which is a proof anyone can add up.
6. **"It depends" is shown by building finishes**, not by looking for
   them: put the team level with a rival at the last playoff place and
   set the other games so the tie turns on the game in question. The more
   games are left, the more room there is to build, so this is easiest
   in week 1.
7. **Only then a branch**, on a game that a near team other than ours
   plays, most dangerous rival first. Positions that agree on every
   record and row are worked out once, and a division's own title
   branches over its four teams' games alone (Lemma 6).

What that settles, and what is left:

| Question | Settled by a rule, in any week | Still needs branches |
| --- | --- | --- |
| The side to want in the team's own game | Lemma 5 | Never |
| Whether a game's result can matter at all | Theorem A | Never |
| What games between other teams do to a strength tiebreak | Lemma 3, a sum | Never |
| Out of first place on records | The flow | Never |
| Clinched first place on records | Each rival's best is below our worst | Never |
| Not clinched, not out, a game decides it, a game is mixed | Built finishes | Never |
| Clinched or out when a tiebreaker is in play | Our own games, apart teams and strength, by rules 1 to 4 | The near teams' other games |
| A side never hurts in a game between other teams | No rule can exist (the Rams example) | The near teams' games |
| A wild card on records | Bounds, when they are enough | The near teams' games |
| Magic numbers that are valid | As for "clinched" | As for "clinched" |

Two facts say the branches that are left can't be argued away. The Rams
example shows a rival's result has no fixed direction. And whether a
team can still finish in the top few places, which is what a wild card
asks, is NP-complete in general (McCormick, 1999, as reported by Wayne,
2001), while first place is not. So in the worst case some branching is
part of the mathematics. It is only ever over near teams' games: a
handful in the last weeks, and before that the questions that would
need many branches are mostly ones whose true answer is "it depends",
which rule 6 answers without any.

If time still runs out, the answer is "ran out of time", kept apart
from "it depends". The method is free to be clever about order and
speed, because nothing trusts it.

### 5. Every answer carries a certificate

The diagram shows the path of one answer: the search makes it, the
checker verifies it, and only then is it published.

```mermaid
flowchart LR
    accTitle: How a clinching answer is trusted
    accDescr: The search, which is not trusted, produces an answer and a certificate. A small checker verifies the certificate with the standings code. Only a verified answer is published. An answer that fails is dropped and the build reports it.
    S[Search: clever, not trusted] --> C[Answer and certificate]
    C --> K[Checker: small, proven]
    K -->|verified| P[Published]
    K -->|fails| D[Dropped, build reports it]
```

A claim about **some finish** carries that finish: a result for every
game left. The checker plays it through the standings code and looks at
the value. A game that decides a goal carries two finishes that differ
only in that game.

A claim about **every finish** carries a tree. Every step in it names
the lemma that allows it, and the checker tests that lemma's condition.
It accepts three kinds of step, three kinds of leaf and one kind of
branch:

| Node | Says | The checker verifies |
| --- | --- | --- |
| Own-game step (Lemma 5) | Our team's game is set to its worst result for a "clinched" claim, its best for "out of reach" | The game is our team's and the result is the right one |
| Skip step (Theorem A) | This game can't matter | Neither of its teams is ours, a near team, or an opponent of one |
| Apart step (Lemma 1) | This team finishes on the same side of ours whatever happens | Its bounds, added up again |
| Split on a game | Each result is covered below | There is a branch for every result the claim allows |
| Records leaf | Every rival that matters is apart | The bounds, added up again from the fixed results (Lemma 1) |
| Settled leaf | The near teams' games are all fixed and no tie involving our team's record goes past conference record. A team the claim's own cap keeps below our record is not a near team | It plays one finish through the standings code, with every such team below our record, and reads the steps used (Lemma 2) |
| Margin leaf | Ties that reach strength of victory or schedule come out the same way in every finish | The range of each margin, added up again (Lemma 3) |

A claim about pairs of finishes (can't matter, never hurts) is a tree
over the other games whose leaves hold one such proof for each result of
the game in question, and the values are compared.

So what has to be right is short: the standings code (checked against
the real playoff seeds of every season since 2002), the checker, which
has no search in it, and the lemmas of point 3. The search, its ordering, its
budget and anything added later to make it faster can be wrong without a
wrong fact reaching the page: a bad certificate fails, the fact is
dropped and the build reports it.

**Theorem B, what a verified answer guarantees.** If the checker accepts
a certificate, the claim holds for every finish and every score, given
that the standings code follows the NFL's procedure through strength of
schedule.

*Proof.* A tree the checker accepts has a leaf for every finish, since
each split covers every allowed result and each lemma step loses none
that matters (Lemma 5 keeps the worst case, Theorem A and Lemma 1 change
no value). Each leaf's value is constant over its finishes by the lemma
named in the table. Points and the coin
toss only ever turn a value into Open, which no leaf may call In or Out. ∎

**How complete it is.** When the search finishes inside its budget the
answer is exact: either the claim is proven, or a finish that breaks it
is shown. The one gap is depth 4: a finish that "comes down to points"
counts against a clinch even if no real score could turn it. Such answers
are marked "open only on points", so the gap is counted, not hidden.

### 6. How the proof is checked

A proof in words can have a hole, so each layer below is run by a
machine.

| Layer | What it shows | When it runs |
| --- | --- | --- |
| Checker in the build | Every published fact has a certificate that verifies | Every site build and every odds computation |
| Kani proofs of the checker | The range a margin leaf adds up really bounds every finish, the bounds in a records leaf really hold, a tree with a missing branch is refused, and nothing overflows. Each within a stated bound (a few games and teams) | Every pull request that touches it, and weekly ([FV-006](../../../standards/docs/formal-verification.md)) |
| Every finish of the last week | For each season since 2002 (without 2022, as in 0024), all 43 million finishes of its last week (3 to the power 16) are played through the standings code. Every claim about every team is compared with the truth: clinched, out, each number, each game's class and side, and Theorem A itself | Weekly; a short version (no ties, 65,536 finishes) on pull requests |
| Every finish of made-up short seasons | Seasons of one, and for one conference two, games a team, where "week 1" is also the last week: all 32 teams start 0-0 and every finish is played. This is the early-season case, everyone level, with nothing left to chance | Weekly; a short version on pull requests |
| Random finishes of every week | In weeks 1 to 18 of each season since 2002, no random finish contradicts a claim, as in 0024, now with each game fixed each way | Pull requests (four weeks spread over a season); every week, weekly |
| Real seasons played forward | A fact proven in one week still holds after the real results of every later week: a clinch never comes undone, a team that is out stays out, a game that "can't matter" never did, and at the end every claim agrees with the real seeds | Pull requests |
| Fuzzing, once the proofs stand (Jim, 2026-12-26) | Random schedules, weeks, results, ties and scores, steered toward rare tiebreakers (three-way ties, ties that reach strength of schedule or points), each run through the whole method and compared with the standings code. Any mismatch is saved as a permanent test with its season inline | Weekly, and for longer by hand ([fuzzing standard](../../../standards/docs/fuzzing.md)) |
| The judge itself | The standings code is what every check above trusts, so it is checked three ways that don't use the method: the real seeds of every season since 2002, the clinches and eliminations the NFL announced, and a second, plain copy of the tiebreakers written from the NFL's text and kept only in the tests. The fuzzer feeds both copies the same seasons; where they differ, one is wrong | Pull requests; weekly |
| Break it on purpose | Each proof and check is shown to fail when the code is made wrong, as the standard asks | When a proof is written |
| The league's own announcements | Each clinch and elimination the NFL announced in past seasons is found the same week | Once, then as a test |

The standings code seeds both conferences for one finish in about 4
microseconds (measured on the week 15 snapshot), so every finish of a
final week takes about 3 minutes for a season on one core.

The checker and the search move out of the CLI into a small crate of
their own, `bear_down/clinch`, which depends only on `bear_down/core`.
Kani needs a crate that small, and the page can load it later. It is
listed in `docs/verification.toml` (FV-001). It is not risk-critical in
the standard's sense; it is listed because Jim asked for proof.

### 7. Magic numbers, exactly

Today a rival's number is the gap in records, plus one when the team
could lose the tie. From now on a set of numbers is published only when
it is:

- **valid**: every finish in which the team's wins and each rival's
  losses reach the numbers is In, shown by a tree; and
- **tight**: for each number, a finish that reaches one fewer and is not
  In, shown by that finish.

"Wins needed" is the same pair of proofs with no rival's losses counted.
Three-team ties, strength of victory and strength of schedule are then
inside the numbers and not an extra one on top. Where two sets of
numbers are both valid and tight, the one with the lowest biggest number
is shown, as 0025 reads them.

### 8. What decision 0025 gets from this

For a team, a goal, a game and a result: the ledger after that result
(state, wins needed, a number for each rival), each part with its
certificate. And for the game itself: whether it decides the goal, can't
matter, or matters only at a named depth ("only through strength of
schedule"), and whether a side never hurts or the game is mixed.

The order of the work follows Jim's rule of 2026-12-26, never to build
on what a planned change replaces. 0025's first to-do
(scenarios-1, done, [`moves.rs`](../../clinch/src/moves.rs)) waited
for exact-1 (done, see [What is built](#what-is-built)) and no
longer: exact-1 moves the search into its own crate and changes no
answer, so scenarios-1 is then written once, in the place it stays, and
its ledgers carry certificates from the start. The later to-dos make the
same ledgers more exact without changing their shape, so nothing in the
scenarios work is done twice.

### 9. What the simulator is still for

Not every output can come from proofs. The rules say what is certain, and
they say nothing about how likely an uncertain thing is.

| Output | Needs win chances? | After this decision |
| --- | --- | --- |
| Clinched, out of reach | No | Proven, strength steps included; first-place answers any week |
| Wins needed, magic numbers | No | Proven valid and tight |
| Which games count, and through which step | No | Proven, for every game |
| The side to root for when one side never hurts | No | Proven |
| The ways to clinch this week | No | The same search, each way with its proof |
| The seeding if today's scores hold | No | The standings code, as today |
| The side to root for in a mixed game | Yes | 0025's order, then the estimates |
| How much a game matters | Yes | Estimates |
| A team's chance of a playoff spot, the division, a seed | Yes | Estimates. Late in a season they could be added up exactly, see below |
| Super Bowl chances | Yes | The simulator: playoff games are not settled by rules, and a team's strength is uncertain ([0013](0013-uncertain-team-strength.md)) |
| Anything before the search finishes in budget | Yes | The simulator, beside the record facts that are certain |

So the simulator goes from every answer that is a matter of rules, and
stays for every answer that is a matter of chance.

One part of it may still go. The tree that proves a claim also splits
the finishes into groups with one value each, and with a fixed win chance
for each game a group's chance is a product. Adding them up gives a
regular-season chance with no sampling and no noise. It only works while
the tree is small, and it treats games as independent, which 0013 does
not. The last to-do measures both before anything changes.

### 10. Points, and decision 0005

0005 ends every tie that is level on strength of schedule with a coin
flip. That stays right for simulated seasons, which have no scores. For
real standings, the standings code gains the points steps it has data
for: the two points rankings and net points. Net touchdowns are not in
the data, so that step and the coin toss stay Open.

Until every game that feeds a tie is final, a finish that reaches these
steps is Open. This changes `bear_down/core`, so it lands once, outside
game hours, and starts one new odds computation
([0019](0019-odds-computed-on-events-served-by-the-api.md)).

### 11. Early, mid and late season

What is proven doesn't depend on the week. Theorem B covers any
certificate the checker accepts, the Kani proofs are about the checker,
and a claim about some finish is checked by playing that finish, in
September as in January. What changes with the week is how much the
search can find, and which tests can know the whole truth.

| | Week 1, everyone 0-0 | Mid season | Last four weeks |
| --- | --- | --- | --- |
| Clinched, out of reach | Proven: nobody is either (a finish each way for every team) | First place by the flow; a wild card when the search finishes | Proven, strength steps included |
| Magic numbers | None: no rival is close to passed | Against rivals on record only, where the search finishes | Valid and tight |
| Which games can matter (Theorem A) | Proven: all 16. No game is points-only, because every team is an opponent of a team in either conference | Proven: still nearly all | Proven: the list shrinks week by week |
| A game decides the goal | Shown by two built finishes; expected for nearly every game, measured in the to-do | The same | Found or ruled out |
| A side never hurts | The team's own game, by Lemma 5. No other game: the Rams example | The same | Other games by branching |
| Every other game | "It depends", proven by four built finishes; the pick comes from the estimates | Mostly the same | Mostly settled by the rules |
| Ran out of time | Expected to be rare: there is the most room to build. Measured | Expected most often here, for wild cards. Measured | Rare today (a few hundred positions a question) |

So in week 1 the page would say, with proof: nothing is clinched,
nobody is out, and every game this week can still decide your team's
season, your own game directly, your rivals' games through the
standings, and the rest only through strength of victory or schedule.
It would not say which side to want in those games, and not because
the search gave up. The algorithm runs for the whole season in week 1,
and its answer for nearly every game is "it depends", shown by finishes
in which either side is the one the team needs. That is a proven fact
about the rules, so the picks stay with the estimates until a side
stops being able to hurt. That is Jim's point about week 1: everything
matters, and the rules can prove exactly that.

Tests that know the whole truth need few games left, so by themselves
they would only cover late season. Three things in point 6 close that
gap: made-up short seasons put the everyone-level start under the same
every-finish check; random finishes run in every week; and real seasons
are played forward, so anything said early is held against what happened.

## What is built

### Which games matter (exact-4, 2026-12-27)

For each game this week and each goal, one of these, from the last three
games on:

| Answer | What it rests on |
| --- | --- |
| It can't matter | A proof that every result gives the goal the same value, whatever else happens |
| One side never hurts | A proof for that side, and a finish in which it is the better one |
| It depends | A finish each way |
| It can matter | A finish one way; the proof for that side ran out of time |
| Ran out of time | Nothing, and nothing is said |

"Never hurts" is a claim about pairs of finishes that differ in one game.
Its certificate is a tree over the other games
([`clinch/README.md`](../../clinch/README.md) lists its leaves), and
`clinch/src/pair.rs` checks it. A finish is built on purpose where only
strength is at stake, by balancing the margin on the game, and drawn at
random otherwise. A game is off the list of games that matter only when it
can't matter for any of the seven seeds. A tie that goes to points is set
aside, as everywhere here ([exact-5](../../issues/exact-5-points-steps.md)).

The page: a proven side goes before a counted one, and before the odds. A
game that can't change the team's seed is no pick, whatever the odds say,
and a game that can is never "Doesn't matter". "It depends on other games"
keeps its pick and its place.

**The Bears on 2026-12-27.** Every side Jim listed for the No. 1 seed is
proven never to hurt, and so are the Eagles over the Texans and the Seahawks
over the Rams, which had none. Commanders at Vikings and Giants at Lions
depend on other games for the No. 1 seed and never hurt for the North. The
Browns at the Ravens, the Bengals at the Colts and the Patriots at the Jets
can't change the Bears' seed. Buccaneers at Falcons ran out of time: strength
of victory cancels out, and strength of schedule doesn't. Bears at Vikings
can't matter in either of the two cases Jim was given.

**The five sides that did worse** (0025) all come out as "it depends" or on
the other side.

**Held against finishes.** Eleven seasons' ends with six games open, every
one of the 729 finishes of each, ties included, all 32 teams and four goals:
8,448 answers, 10 of them not settled, and each of the others exactly what the finishes
say. Whole weeks of four seasons, against random finishes: none broken.

**Time.** All 32 teams, one core: 1 second more in week 17 of 2024 and week
18, 5 to 7 more in week 16 of 2023 and 2025, where playing out each result
already takes about 40. No answer takes more than its fixed number of
positions, so past that it is "ran out of time".

Not done here: numbers that are proven tight
(`exact-4`, done [below](#numbers-that-go-no-lower-exact-4-and-exact-11-2027-01-01)),
the depth at which a game matters, and wild card races with many teams level, where most answers still run
out of time ([exact-12](../../issues/exact-12-settle-more-games-in-time.md)).

### Certificates and a checker (exact-1, 2026-12-26)

The search moved out of the CLI into the
[`bear_down/clinch`](../../clinch/README.md) crate, which depends only on
`bear_down/core`, and no answer changed: the CLI's tests, the app's
fixtures and the check against random finishes pass as they were. What
is new is that nothing the search says is published on its word.

- **Every fact carries a certificate**: clinched, out of reach, wins
  needed, each magic number, each list of results that clinches, what
  else it takes when winning out isn't enough, and "no finish has this
  seed", for the playoffs and for each of the division winners' four
  seeds (the seed goals came in with pull requests 2287 and 2299 the
  same day). What
  a fact means as claims about every finish is written once
  (`clinch/src/claim.rs`), and the checker works the claims out again
  from the fact.
- **The checker has no search in it** (`clinch/src/check.rs`). It walks
  the tree, tests the condition of the lemma each step names and plays
  leaves through the standings code. The CLI asks only through
  `clinch/src/verify.rs`, which builds its answers from the facts that
  verified.
  A fact that fails is left off the page, and the site build and the
  odds computation print it with a count of what verified.
- **The tree is point 5's, a little smaller.** Own-game steps, splits,
  records leaves and settled leaves are as in the table. A team apart
  from ours and a game that can't matter get no step of their own: the
  leaf is where they are set aside, and its check is the test of Lemma 1
  and Theorem A (every team with a game still open has to be apart, on
  bounds the checker adds up). A fifth node, the capped leaf, covers a
  magic number's own condition: a rival already past what the number
  lets it finish on. Margin leaves came with exact-3, below.
- **One condition the search never had to meet is now tested**: an
  own-game step moves a finish to one where the opponent has more half
  wins, so it is allowed only when the claim sets no limit on that
  opponent. Every published claim meets it.
- **"Not clinched", "not out" and "this seed is possible" carry a
  finish** where the search finds one, and the checker plays it. A seed
  comes off the page only by a verified "no finish has this seed". That
  claim gets no own-game step, since another win can take a team past a
  seed: it has one tree for each way the team's own games can go. Its
  records leaf has a third test, from pull request 2299: the seeds ahead
  of the team, counted in one go, can't add up to the seed
  (`may_end_on` in `clinch/src/rules.rs`, with its reasoning).
- **Kani proves three things about the checker**
  (`clinch/src/verification.rs`): a game's range holds every result it
  allows; one step of the bounds a records leaf adds up keeps every
  record inside them, for any records and any game, so by induction any
  number of games, with no overflow; and a split is accepted only with a
  branch for each result still allowed. Each proof was run against code
  broken on purpose (a range that forgets ties, a bound added to the
  wrong side, a sum that wraps, a split that lets a missing tie branch
  through) and failed each time.

Measured on the 2025 season before each week and on the 2026 snapshot in
the tests, for all 32 teams: five goals each (the playoffs and each of
the four division winners' seeds, 160 questions) and, once a team has
four games or fewer left, which of the seven seeds it can still end on:

| Before week | Facts verified | Steps in their certificates | Splits | Biggest certificate | Finishes verified | Open with no finish | Refused |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 to 10 | 0 | 0 | 0 | 0 | 320 each week | 0 | 0 |
| 11 | 0 | 0 | 0 | 0 | 316 | 4 | 0 |
| 12 | 3 | 1,845 | 607 | 1,829 | 302 | 12 | 0 |
| 13 | 22 | 857 | 236 | 703 | 267 | 9 | 0 |
| 14 | 64 | 41,475 | 13,447 | 39,462 | 234 | 4 | 0 |
| 15 | 269 | 400,725 | 129,707 | 114,952 | 286 | 6 | 0 |
| 16 | 359 | 619,572 | 204,538 | 121,296 | 256 | 2 | 0 |
| 17 | 364 | 26,187 | 7,983 | 2,853 | 188 | 1 | 0 |
| 18 | 372 | 1,308 | 126 | 123 | 93 | 0 | 0 |
| 2026, after Bears 21, Packers 19 | 365 | 105,741 | 33,263 | 34,581 | 173 | 0 | 0 |

So through week 10 every one of the 160 questions is answered "not
clinched and not out", each proven by a finish each way, with no
certificate needed and nothing left to the search's word. "Open with no
finish" is the decision's "ran out of time": at most 12 of the 320 finishes looked for, in the
weeks when wild cards are first settled.

The splits a question needs are the same before and after, because the
order of the search did not change: it already set the team's own games
first, never split on a team apart from ours, and split only where
records did not decide. What changed is that each of those steps is now
written down and tested. Working out all 32 teams' sections and the
standings marks on the 2026 snapshot took 1.48 seconds before and 2.95
after, in a release build. The difference is finding and playing the finishes that show an open
goal is open (about a fifth of it when measured), writing the trees,
checking them, and proving each listed way to clinch a second time.

Not done here, and where it is: numbers were proven valid, not yet tight
(`exact-4`, done [below](#numbers-that-go-no-lower-exact-4-and-exact-11-2027-01-01)).
The comparison with every finish of a last week is below (exact-2).

### A tie that can't change the goal (exact-9, 2026-12-27)

A finish used to count as unsettled whenever a tie our team is in came
down to strength of victory or later. Now it has a range: the best and
the worst seed the team can get over the ways the tie can go
(`seed_range` in `clinch/src/rules.rs`). A goal is reached when the worst
seed reaches it and missed when the best doesn't, and the checker's
settled leaf uses the same range. So the Bears, level with the 49ers at
13-4, are the No. 2 seed or better either way, and their No. 2 seed takes
exactly what the North takes: beat the Lions and any Vikings loss.

With fewer finishes to stop at, the search's old way of picking a set of
numbers (raise one rival for each finish found) sometimes raised the
wrong rival or gave up. It now starts with every rival one above its
number on records and lowers each in turn while the proof still holds.

Held against 2,000 finishes: the other conference's games, which move
nothing here but strength, are replayed eight times each with the coin
tossed at random, and the real seed was always inside the range.

Before each of the last five weeks of 2004 to 2025 (without 2022), and
weeks 14 to 16 of the 2026 snapshot, for all 32 teams and seven seeds:

| Of 10,861 open rows | Rows |
| --- | --- |
| Now proven clinched, or out of reach | 17, and 108 |
| Smaller magic number | 607 |
| Numbers where there were none | 340 |
| Fewer of its own wins are enough | 39 |
| Shorter way to clinch | 25 |
| Magic number one higher (another choice of divisions or rivals) | 5 |

The work for one week took 1.5 to 2.5 times as long in most weeks: 2.2
seconds instead of 1.4 on week 16 of 2026, 17 instead of 12 for the
slowest week measured (week 15 of 2025). "Every finish of a last week"
below holds it against every finish.

### Strength of victory and schedule, exactly (exact-3, 2026-12-27)

A tie that reached strength of victory or of schedule used to count as
unsettled while any game was left. Now its margin is added up
(`clinch/src/margin.rs`, Lemma 3): the records so far, and one term for
each game left. When the range stays on one side of zero the tie comes
out the same way in every finish, and the **margin leaf** says so. The
checker plays one finish, reads the steps the standings code took, and
adds up the range of each margin again: at strength of victory the teams
kept are level with each other and ahead of the rest in every finish, and
a tie that goes on to strength of schedule was level on strength of
victory in every finish too.

- **When a range crosses zero** the search plays the finish at its far
  end, which is nearly always the one it was looking for, so an open goal
  is shown open by a real finish. Only when that finish goes the other way
  does it fix one more game, the one that moves the margin most, and at
  most 300 of them for one question. When a question then gets too big,
  the answer is the one it had before, so knowing more never says less.
- **Teams with a different number of wins** (10-6-1 against 9-5-3) are
  compared as Lemma 3 says, each sum multiplied by the other's wins. A
  team with no wins counts as 0, as in the standings code.
- **Kani proves the range is exact** (`a_margins_range_is_exact`): one step
  of the sum, for any weights and results, holds every finish and reaches
  both ends, so by induction any number of games does. It failed, as it
  should, against a range that takes the wrong end, one that counts the
  home team twice and one that lets a sum wrap.
- **Jim's case of 2026-12-27 is a named test.** The Bears win out, the
  49ers lose to the Chiefs and the Cardinals and beat the Eagles, and both
  finish 14-3. On the week 15 snapshot the margin runs from 308 below zero
  to 588 above it, so it is open, and proven open. A win by a team the
  Bears beat and the 49ers didn't adds to it (the Lions count twice), and
  a win by a team only the 49ers beat takes away. Once enough of those
  games go one way the No. 1 seed is certain, with games still left.

What it finds earlier, for all 32 teams before each of the last five
weeks of 2004 to 2025 (2022 is left out: its cancelled game left
two teams a game short) and on the 2026 snapshot. Held against
`exact-9` alone, no certain answer and no witness was lost, no team needs
more wins and no row's biggest number grew. These are new:

| Goal | Newly clinched | Newly out |
| --- | --- | --- |
| Playoffs | 5 | 7 |
| Division | 1 | 1 |
| No. 1 seed | 0 | 2 |
| No. 2 seed or better | 0 | 4 |
| No. 3 seed or better | 2 | 4 |

Each is one team before one week. Besides those, 28 more single seeds are
ruled out, 24 magic numbers are smaller and one is new, 25 rows need
fewer wins, and 109 more open goals have a finish each way.

Against the week the news reported:

- **Same week, one week earlier than we had it:** the Rams' division and
  the Seahawks' elimination on strength of victory (week 17, 2024), the
  Broncos' elimination (week 17, 2023), the Packers' (week 15, 2017), and
  the playoff berths of the Patriots (week 14) and Bengals (week 15) in
  2015.
- **Still a week late:** the 2020 Steelers clinched a playoff berth in
  week 14. The search finds no finish that keeps them out and runs out of
  positions before it proves there is none, so we say "not yet".
- The other new answers were not looked up. The checker verified them
  all.

The 2026 snapshot, all 32 teams, takes 3.0 seconds of search and
checking where it took 1.9, and its slowest single question 1.0. Across
the seasons the slowest is 3.6, and was 3.5. (Release build, four weeks
running at once.) Most of the difference is finishes played at the far
end of a range.

On the standings of the night it was built (through December 26, 2026) no
mark changed. The Jaguars' No. 3 seed needs two wins instead of three, and
the Bengals' is counted against another division, with a total one higher.

The list of every way to clinch gains from it too. A list that could only
"come down to strength of victory" moves to the certain ones once no game
left can turn that tiebreaker around, and longer lists that hold it go.
Before the last week of 2019, "the Titans beat the Texans" is enough for
the playoffs where it was a maybe. Over the last two weeks of 2010 to 2025
50 lists changed that way, and one (the 2016 Falcons) grew past 12 ways, so
its row keeps the short way.

Not done here: a tie that reaches points still counts as unsettled while
games are left (section 10), a few races are certain in every finish that
the search can't prove yet (the 2003 Cowboys before the last week, by
`exact-2`'s check), and numbers were proven valid, not yet tight
(`exact-4`, done [below](#numbers-that-go-no-lower-exact-4-and-exact-11-2027-01-01)).

### Every finish of a last week (exact-2, 2026-12-27)

A crate of its own, [`bear_down/clinch_truth`](../../clinch_truth/README.md),
holds what the calculator publishes against what the finishes show. Where
teams end comes from the standings code alone, with every coin toss played
both ways, and what an answer means is written again from the page's words,
so neither the search, the checker nor the list of claims judges itself.

- **No published answer was wrong.** For the last week of all 23 seasons,
  every one of the 43,046,721 finishes was played, ties included, against
  10,208 published answers: clinches, eliminations, wins needed, magic
  numbers, losses that help, seeds that are gone, and lists of results that
  clinch (every way to clinch, too). None was broken.
- **5,663 of 5,799 are shown to say no less than they could**: made one
  step stronger, a finish breaks them. Another 96 say the same thing one
  step stronger. The other 40 are right and too cautious. In 39 of them, in
  four seasons (2002, 2003, 2005 and 2025), some finish rests on strength of
  victory or schedule and the search ran out before it had a proof. In one
  the search kept a number higher than it needed (`exact-11`, mended
  [below](#numbers-that-go-no-lower-exact-4-and-exact-11-2027-01-01)).
  It was 229 before exact-9 and 113 before exact-3.
- **Not held against every finish**: the side given to each game
  (scenarios-1), which has tests of its own.
- **Everyone at 0-0**: five made-up seasons of one and two games a team,
  each of the 65,536 finishes without ties, with nothing broken.
- **Lemmas 1 to 6 and Theorem A held** in every finish without ties of the
  last weeks of all 23 seasons, with one game changed at a time. A named
  test keeps the Rams, Seahawks and 49ers season of point 3.
- **Seasons played forward**: for all 23 seasons, what was published before
  each week stayed true in every later week and at the real end.
- **Broken on purpose**, the check failed each time and named the finish: a
  division rival left out of the records test, a magic number one lower than
  the claim proves, and strength of victory called settled too early.

Pull requests run the versions without ties, in about a minute. The full
run takes about 3 CPU-minutes a season and is a command; putting it on the
job runner every week is
[exact-10](../../issues/exact-10-every-finish-weekly.md).

### Numbers that go no lower (exact-4 and exact-11, 2027-01-01)

Point 7's second half. For each number the search now tries one lower
([`clinch/src/tight.rs`](../../clinch/src/tight.rs)):

- **A finish reaches one fewer and isn't In**: the number is tight, and the
  checker plays that finish (`check::tight`).
- **One fewer is enough and covers more finishes**: the number goes lower.
  The search used to lower each number once, from one above records to
  records. A tie on a team's record leaves half a win over, so a rival that
  could no longer win the division kept a 1. Before the last week of 2014
  the Panthers' page asked for a Saints loss nobody needed (`exact-11`).
- **One fewer covers the same finishes**: the number stays. Taking it out
  would drop rivals that are still in the race from the page, for nothing.
  This one is the search's word, held against random finishes in the tests.
- **Not known**: time ran out, or the finish the search stopped at rests on
  a tie it can't settle. The number is proven valid and may be too high.

Counted for the playoffs and the four division winners' seeds, all 32
teams, 2004 to 2025 without 2022 (`clinch-truth numbers`):

| Weeks left | Numbers | Tight | Say the same | Too high | Not known |
| --- | --- | --- | --- | --- | --- |
| 1 | 1,172 | 1,011 | 157 | 4 | 0 |
| 2 | 3,715 | 2,561 | 1,121 | Not told apart | 33 |
| 3 | 9,409 | 4,696 | 4,127 | Not told apart | 586 |

The 4 are the 2005 Giants' numbers for the playoffs. The search can't settle
them and playing every finish does: they were already in, by strength of
victory and schedule. With more weeks left there are too many finishes to
play, so a number that is too high is among the unknown.

Of 10,080 answers in those weeks, 32 changed. Most are a No. 2 or No. 3 seed
that is now counted against other divisions: those are the search's choice,
it works out every choice, and the one with the smallest magic number is
shown. The build's log says how many numbers rest on that choice, next to
the count of each kind above.

Every finish of the last week of all 23 seasons was played again: nothing
broken, and nothing higher than it needs to be for no known reason. Such an
answer now fails the check, as a wrong one does. Finding the finishes took 3
seconds more for all 32 teams on the 2026 snapshot (2.2 before), and 3.5 more
(28.5 before) three weeks before the end of 2021, the slowest week measured.

Not done here: settling the 623 that are not known or too high. The next
section settles 211 of them.

### A number keeps its rival apart (exact-12, 2027-01-02)

A magic number is a condition: "once our wins and the Chiefs' losses add up
to 5". In the finishes it is about, the Chiefs end on no more than some
record, their cap. The records leaf has always counted that cap. The settled
and margin leaves did not: a rival still able to reach our record on its
games alone counted as a near team, cap or no cap, and had to have every
game fixed. With eleven such rivals and three games each, the tree had a
branch for every way their games could go, all of them ending the same
way. The search ran out of positions, so the number stayed one higher, or
stayed "not known".

**Corollary of Lemma 1, for a claim with caps.** A team whose cap is below
our final record is apart in every finish the claim covers.

*Proof.* The claim covers only finishes in which the team ends on its cap
or below, and that is below our record. Lemma 1 asks no more of an apart
team than that. ∎

So Lemma 2 holds with those teams' games open, for the finishes the claim
covers: the teams above us are the same, and everything else is decided
among teams on our record, whose games are fixed. The checker still plays
one finish through the standings code, and that finish has to be one the
lemma speaks of. It now builds one in which every such team ends below our
record (`rules::kept_under`: each of their games goes the way that leaves
them the most room), adds the records up again, and refuses the leaf when
one of them got there anyway. How the finish is built is therefore not
trusted. A rival whose cap is at our record or above is a near team as
before.

Nothing else in the checker changed, and a proof without caps is checked
exactly as before. The search asks the tiebreakers as soon as no team can
still finish level, and plays the caps out only when it needs a real finish
to show.

Counted as above, 2004 to 2025 without 2022 (`clinch-truth numbers`):

| Weeks left | Numbers | Tight | Say the same | Not known, before | Not known, now |
| --- | --- | --- | --- | --- | --- |
| 1 | 1,172 | 1,011 | 157 | 4 | 4 |
| 2 | 3,713 | 2,569 | 1,117 | 33 | 27 |
| 3 | 9,426 | 4,964 | 4,081 | 586 | 381 |

Three weeks before the end of 2021 the Bills, 8-6, needed 6 against the
Chiefs, 10-4, for the No. 1 seed. They had beaten the Chiefs, so level was
enough: the number is 5.

Of 10,080 answers in those weeks, 163 changed. In 35 the goal's magic
number, the biggest of its rivals' numbers, is lower, and in none is it
higher. In the others a rival's number moved while the biggest stayed: each
rival gives its one back in turn, biggest first, so one that now goes lower
can leave another where it was. On the 2026 snapshot one answer of 160
changed: the Browns' number against the Bengals for the No. 3 seed, 5 to 4.

The search also keeps what it asked on the way to a number and reads it
again for "why not lower", and it asks whether one fewer says the same
before it looks for a finish. The count for all 23 seasons took 2 minutes 50
seconds before and takes 2 minutes 25 now, on one core, and the slowest
week, three weeks before the end of 2021, 18 seconds in place of 25.

Held against the truth three ways. Every finish of every last week, all 23
seasons: nothing broken, nothing missed. A new long check,
`clinch-truth aimed`, builds finishes that reach each set of numbers and no
more, since a finish drawn at random almost never has eight rivals lose
just enough: 70,477 finishes over the last three weeks of every season,
nothing broken. And the tests take a rival's cap away and see the same proof
refused. Playing the wrong finish at the leaf on purpose broke 94 promises in
the aimed check and all four new tests.

What is left, 412 numbers, is mostly the No. 2 and No. 3 seeds: the teams
of the divisions those numbers are not counted against have no cap, and
every way their games can go is still a branch
([exact-12](../../issues/exact-12-settle-more-games-in-time.md)).

## Alternatives

- **Hand the question to a SAT or SMT solver** and keep its proof. The
  solvers are stronger than our search and their proofs can be checked.
  But the proof would be about our translation of the tiebreakers into
  formulas, a second copy of the rules that nothing ties to the standings
  code, and it brings a new dependency. A tree checked by the standings
  code itself keeps one copy of the rules.
- **Prove the whole thing in a proof assistant** (Lean, Coq). The
  strongest guarantee, and far more work than everything else here
  together, in a language the repo doesn't use. Kani on the checker plus
  every finish of a real week covers the same ground at our size.
- **Only run every finish.** It needs no cleverness and is the ground
  truth in point 6, but with two weeks left there are over a thousand
  trillion finishes. It can check the method; it can't be the method.
- **Keep sampling random finishes.** That is today's evidence. It has
  held, and it can't see a finish it never draws.
- **Count only records** (the flow alone). Fast in any week and already
  exact for "can't finish first", but blind to every tiebreaker, which is
  where Jim's question starts.
- **Call every tie past conference record uncertain**, as today. Sound,
  but it is why a game between two other teams never counts.

## How we will know it is right

Only trials have been run, none of them committed: the timing and the
margin formula on the week 15 snapshot, and Lemma 5 and the false
"rival's loss" guess on 300 random whole seasons (point 3). Everything
else is a to-do, and each to-do's pull request reports its own counts:

- how many facts were published and verified, and how many certificates
  failed (the aim is none, and a failure is a bug in the search, never a
  wrong fact on the page);
- the comparison with every finish of each final week since 2002;
- how many answers are "open only on points", and how many "ran out of time"
  from the budget, by week;
- how many clinches and eliminations are found earlier than today's
  search finds them.

## Cost at scale

It runs where the numbers run today: in the site build and after each
final, under 3 seconds for all 32 teams on most days. Proving every
game's class and side for every team is more work, and how much isn't
known. The first to-dos measure it and set a limit; past the limit the
answer is "ran out of time" and the page falls back as it does today. The
weekly run of every finish is about 3 minutes a season on one core, a
little over an hour for all of them, on the job runner.

| Scale | Extra money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1,000 MAU) | $0 | Build and odds computation time; about an hour a week of the job runner's free time | About eight pull requests, one for each to-do |
| 5x (5,000 MAU) | $0 | The same: the work doesn't grow with fans | None |
| 100x (100,000 MAU) | $0 | The same; static files are free to serve | None |

## Downsides

- **More code, and harder code.** A search, a certificate format and a
  checker, where today there is a search.
- **Something is still trusted.** The standings code, the checker and
  three lemmas. That is far less than a whole search, and each is
  tested against every finish of real weeks, but it is not nothing.
- **It can still say "ran out of time".** The problem is hard in general, so
  for some wild-card questions, most likely in mid season, time will run
  out. How often is measured, not assumed.
- **Points stay Open until the games are final.** The site will say
  "would come down to points" where the league's own scenarios sometimes
  go further.
- **A second crate in Bear Down**, and one change to `bear_down/core`
  that restarts the odds once.
- **"This game matters only through strength of schedule" is true and
  usually unlikely.** How likely is not a question the rules can answer,
  so the page has to say "can", never "will".

## Sources

- B. L. Schwartz, "Possible winners in partially completed tournaments",
  SIAM Review 8 (1966): first-place elimination as a maximum flow.
- S. T. McCormick, "Fast algorithms for parametric scheduling come from
  extensions to parametric maximum flow", Operations Research 47 (1999):
  finishing in the top few places is NP-complete.
- D. Gusfield and C. Martel, "The structure and complexity of sports
  elimination numbers", Algorithmica 32 (2002).
- K. Wayne, ["A new property and a faster algorithm for baseball
  elimination"](https://www.cs.princeton.edu/~wayne/papers/baseball.pdf),
  SIAM Journal on Discrete Mathematics 14 (2001).
- The NFL's tie-breaking procedures, as listed in
  [0005](0005-tiebreakers.md).
