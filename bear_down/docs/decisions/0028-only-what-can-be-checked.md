# 0028. The app shows only what can be checked

- Status: Proposed; accepted by Jim's approval of the pull request that adds
  it
- Date: 2026-12-27
- Builds on: [0024](0024-rules-first-then-ratings-then-odds.md),
  [0026](0026-clinching-answers-carry-proofs.md) and
  [0027](0027-a-pick-is-proven-from-stated-axioms.md)
- Will replace, as its steps land: [0002](0002-optimize-super-bowl-odds.md),
  [0003](0003-own-monte-carlo-simulator.md),
  [0004](0004-elo-win-probabilities.md),
  [0013](0013-uncertain-team-strength.md),
  [0017](0017-second-opinions-on-each-pick.md) and
  [0020](0020-ratings-learn-from-the-betting-lines.md)

## Context

Jim, 2026-12-27: "Lets upgrade the whole app to use the new system. All past
weeks, all teams, everything. I just want the verifiable results in the app."

And on starting with the last weeks only: "I think our algorithm is not good
enough if we can't do week one. That is the fun of the app that we have picks
for the whole season."

## Decision

### 1. What counts as checkable

A result, a record, a schedule or a standing; what follows from them by the
NFL's rules, with a certificate (0026); and a side proven from the stated
axioms (0027). A number that comes from a simulation, a rating or a betting
line is an estimate, and leaves.

*(2026-12-28.)* That includes a side from played-out seasons, however many.
Jim: "the goal would be a fully provable algorithm with zero simulation."

### 2. Picks never go away

A pick needs an estimate until the new method covers the season from week 1.
So today's picks, and the odds that explain them, stay until then. They are
replaced game by game as the method proves them, never by an empty week.

### 3. What leaves now

These steps hold whatever the new method turns out to be:

| Step | What | Where |
| --- | --- | --- |
| This change | Favorites, betting lines and each game's win chance | Picks, Schedule, past weeks, every team |
| Done, 2026-12-28 | The ranking buttons and NFC North mode | Picks, Schedule |
| `rules-first-live-games` | Live odds and "still at stake" | Picks, during games |
| Done, 2026-12-27 | Past weeks gain what was certain then | Past weeks |

### 4. What leaves when picks are proven

| Step | What |
| --- | --- |
| Done, 2026-12-29 | The proven sides replace the estimated picks, game by game |
| `provable-5` | The fans' page stops being a proposal |
| `verifiable-2` | "Our estimates", the swings, leans and "We said then" |
| `verifiable-3` | The old model's scores on How it works |
| `verifiable-4` | The simulator, Elo, the reading of betting lines and the backtest |

Live data and infrastructure are deleted only on a separate yes from Jim.

### 5. What is not settled

Watch says how likely the league is to move a game to another channel, and
what that would cost. It is an estimate, and Jim asked for it on 2026-12-05.
It stays until he says otherwise.

## What was measured

The exact search of 0026, extended to every seed goal at once
(`exact-4`), ran on real standings for all 32 teams. It asks for a side that is
right in every finish, for games between other teams.

| Standings | Sides right in every finish |
| --- | --- |
| 2021, before weeks 5 to 15 | 0 of 4,740. 4,019 are proven to go either way, 721 ran out of time |
| 2024, before week 12 | 0 of 390. 293 are proven to go either way |
| Week 16, five seasons | 0 to 8 a season |
| Week 17, four seasons | 2 to 19 a season |
| Week 18, four seasons | 15 to 50 a season |

Weeks 1 to 4 weren't measured. So a faster search for "never hurts" can't
give early picks: such sides don't exist. They have to come from 0027's kind of
proof, where a side is better on the curve. How far that reaches now is in
[0027, point 10](0027-a-pick-is-proven-from-stated-axioms.md#10-the-same-method-in-every-week). That is why points 3 and 4 are
apart.

## Alternatives

- **Take every estimate off today.** Nearly every week before the last three
  would have no picks. Jim said no.
- **Keep the numbers behind a tap.** 0024 did that. Jim now wants them out.
- **Wait and change everything at once.** Favorites and betting lines help
  no pick on the page, so there is nothing to wait for.

## Cost at scale

| Scale | Extra money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1,000 MAU) | $0 | Build time, up to a minute more for past weeks | Seven pull requests after this one |
| 5x (5,000 MAU) | $0 | The same: the work doesn't grow with fans | None |
| 100x (100,000 MAU) | $0 | The same; static files are free to serve | None |

Once the simulator is gone, the odds computation and its container go too, so
the cost can only fall.

## Downsides

- A fan who liked "49ers favored" has to look elsewhere.
- Until `verifiable-2`, the page still shows Super Bowl odds and points
  under **Why it matters**, and How it works still explains betting lines.
  Both are true of today's picks.
