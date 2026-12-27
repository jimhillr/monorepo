# 0024. Rules first, then ratings, then odds

- Status: Proposed; accepted by Jim's approval of the pull request that
  adds it. Points 1 to 4 are in that pull request. For point 5 Jim chose
  "Words first, numbers one tap away" (2026-12-25), the table below. Picks,
  Schedule and the header after a win are done; live games are in
  `bear_down/issues/rules-first-live-games.md`
- Date: 2026-12-25
- Changes: [0002](0002-optimize-super-bowl-odds.md) (every game ranked by
  its swing on Super Bowl odds) and
  [0021](0021-one-menu-and-a-place-for-everything.md) (what is on Picks)

## Context

Jim, 2026-12-25: "I think our app is currently far too dependent on the
odds and the ELO based on our monte Carlo. Everything on the site should
first do a deterministic check based on guaranteed known rules and tie
breakers then only use elo as a secondary to that and odds only as a
tertiary. Honestly I want odds and percentages to win in our app to a bare
minimum." And magic numbers for "anything that can be clinched", "sometimes
versus two opponents".

That evening shows why. The Bears were 12-3. A Vikings loss to the
Commanders would leave them one win over the Lions from the NFC North, a
fact anyone can check. The page called the game "Too close to call" and
folded it under "games that don't matter to the Bears", because it moved
their Super Bowl odds by 0.2 points.

## Decision

1. **Three sources, always in this order.** What the rules guarantee
   (results, the games left and the NFL's tiebreakers); then how strong
   the teams are (Elo and the betting line); then odds from simulated
   seasons. A page says a lower one only after, or in the absence of, a
   higher one, and never words an estimate as a fact.
2. **Magic numbers** for the division, the No. 1 seed and a playoff spot.
   The number against a rival counts the team's wins plus that rival's
   losses; there is one for each rival still in the way, and for the
   division and the No. 1 seed all have to reach zero. A tie is played out
   with the real tiebreakers. One that rests on strength of victory,
   strength of schedule or points counts as open. They start with four
   games left, and the shortest ways to clinch with three.
   Jim, 2026-12-26: "order the what's certain section in order from least
   favorable to most", then, on five goals of three lines each: "too
   verbose ... we should just list the seed they have clinched ... Then only
   list scenarios that differ", each a "clear combination of win division"
   and its seed. So the section has one row for what is settled, with the
   worst seed left, then a row for each better seed the team can still
   finish on ("Wild card (5 seed)", "Win division (2 seed)", and for the best
   one "Win conference (1 seed)", Jim's words the same day), each with one
   magic number and the shortest way there in one line. A seed is left out
   only when no finish has it: Jim, the same day, on a version that also left
   out the wild cards' seeds and a seed that takes what a better one takes:
   "If a scenario exists for those they should be listed."
   A seed's magic number: the No. 1 seed takes getting past every team in the
   conference, the No. 2 seed past the team's own division and any two
   others, the No. 3 seed any one other. Of those choices the one with the
   smallest number counts, and its number is the biggest of its rivals'.
3. **The rules can make a pick.** A game that counts toward a magic number
   is never "doesn't matter" or "too close to call": when the odds make no
   pick, the page roots for the side that helps, says why in one line, and
   shows no percentage.
4. **A settled question has no odds.** Once a team is in the playoffs, its
   playoff chance and the ranking by it go. A team is out when the rules
   say so, not when no simulated season got it in.
5. **Words first, numbers one tap away**, page by page:

| Where | Now | Next |
| --- | --- | --- |
| Picks, top | Magic numbers, then 3 or 4 odds | Magic numbers; one closed line, "Our estimates", holds the odds |
| Picks, order of games | Swing in Super Bowl odds | Games that count toward a magic number first, then by swing, never shown as a number |
| Picks, each card | "+0.54% Super Bowl odds", a playoff swing, a bar and "Chiefs 40% to win" | The pick and its reason in words; the favorite in words ("49ers favored"); numbers under **Why it matters** |
| Picks, live games | Live odds and "still at stake" percentages | The seeding if today's scores hold, and magic numbers if they do |
| Schedule | "Root for the Chiefs · +0.54%" and win chances | The pick and the favorite, in words |
| Header after a win | "Super Bowl odds up from 7.4% to 11%" | "2 wins away from the NFC North" |
| Standings | No odds | Stays: marks and magic numbers |
| How it works | The record, in Brier scores and percentages | Stays: it is how a fan checks our estimates |
| Before week 14 or so, when nothing is close | The same odds | The same words and order; the ranking still comes from the odds |

## Alternatives

- **Remove every percentage.** Closest to "bare minimum", but the ranking
  early in a season still comes from odds, and hiding them entirely would
  hide what a pick rests on.
- **Reorder only**, and leave the percentages. Least work, and less than
  Jim asked for.
- **Put this in `bear_down/core`**, beside the standings. Every change to
  core makes a new computation of all the odds
  ([0019](0019-odds-computed-on-events-served-by-the-api.md)), and nothing
  here moves an odd, so it lives in `cli/src/clinch/` (since decision 0026
  the search is in the `bear_down/clinch` crate and the CLI keeps the
  words).

## How we know it is right

A finish is only called certain when a search finds no way around it, and
each way is judged by the same standings code the simulator uses. If a
search grows too long, the answer is "not certain", never a guess. On the
last five weeks of every season from 2004 to 2026 (without 2022, whose
canceled game breaks ranking by wins), 300 random finishes each, 731,080
claims were checked and none was wrong. Four of those weeks run in CI.

Jim, 2026-12-26, on "Magic number 3" with two games left: "if they win out
they clinch". The 3 is the
[standard number](https://en.wikipedia.org/wiki/Magic_number_(sports))
(17 + 1 - 12 wins - 3 Lions losses). The Bears won the first Lions game, so
without a second the number would be 2; the Lions can still even the series
and win a tie on division record. Beating them takes off all 3: a Bears win,
a Lions loss and the tiebreaker. Jim, 2026-12-27: "it just says win out to clinch,
but two losses from certain teams can also do it, so we really should
express the full possibility set", so with 12 ways or fewer a row has them
all ([clinch/README.md](../../clinch/README.md#every-way-to-clinch)). The
first version, a tap for each way, was too long: "I meant one line then an
accordion for ALL the details". So a row is one line, the shortest way in a
few words beside a 🪄 and the number, and one tap opens the rest. A way that
can come down to strength of victory shows how low and how high both teams
can still end, never an estimate: "since this is the what's certain section,
I think it would be ideal to just show the maximum possible SoV and the
minimum possible SoV".

On December 25 the odds and the rules took opposite sides in 1 of 40 games
(Broncos fans, 49ers at Chiefs, a 0.17-point swing). Point 5's order gives
that pick to the rules, and the card says what our estimates lean to.

## Cost at scale

It runs in the site build and in the odds computation after each final:
under 3 seconds for all 32 teams on most days, about 12 on the slowest
week checked. Listing every way (2026-12-27) adds under 1 second in the last
two weeks and up to 4 before. A fan's page reads about 5 KB more.

| Scale | Extra money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1,000 MAU) | $0 | None: the work doesn't grow with fans | This PR, then about three small PRs for point 5 |
| 5x (5,000 MAU) | $0 | The same | None |
| 100x (100,000 MAU) | $0 | The same; static files are free to serve | None |

## Downsides

- **More words on Picks.** The odds move further down the page.
- **Two sources can disagree**, as above. The rules win.
- **It is careful, not clever.** The league can announce a clinch on
  strength of victory a day or more before the page does.
- **Numbers start late.** Before the last four games there is no number to
  show, so most of a season still leans on ratings and odds.
