# 0015. Live data apart from the simulation

- Status: Proposed; accepted by Jim's approval of the pull request that adds it
- Date: 2026-12-06
- Changes: the "rebuilt nightly" part of [0009](0009-cloudflare-pages-nightly-cd.md)
  and the "no backend" part of [0001](0001-static-site-rebuilt-weekly.md)
- Plan: [Bear Down in real time](../plans/2026-12-real-time.md)

## Context

Jim, 2026-12-06: "While a game is going on, we should be doing re-deploys
with score updates as rapidly as possible. To do this, our architecture
may be wrong and we likely don't need to run the whole simulation just to
update realtime scores/data", with the goal of "a fan needing no other
site than ours to be a fan".

A score reaches the page today only through the full build, which takes
about 20 minutes (82 seconds of simulation per team, 32 teams, plus the
archive), ran once a night, and reads a file that never holds a score in
progress. The measurements are in the
[plan](../plans/2026-12-real-time.md#where-we-are-measured-2026-12-06).

## Decision

1. **Three loops, not one.** Live game state, estimates made from it, and
   the full simulation each get their own path and speed. None waits for
   another.
2. **Live scores flow without a deploy and without the simulation.** One
   Worker of Bear Down's own serves a small scoreboard file in our own
   format on our own origin. One Durable Object is the only thing that
   calls the score source, on alarms, in game windows only. No Cron
   Trigger, KV or R2.
3. **The fan's browser never calls a score vendor.**
4. **Estimates are worked out in the page** from the guide's published
   swings and the live file, and are always labeled as estimates. They
   never change a pick.
5. **The simulation stays at build time** and its output stays static
   files. It runs when a game goes final rather than once a night: hourly
   on game days now (phase 1), within minutes of a final once it is fast
   (phase 3). A data refresh is a deploy of the same `main` commit.
6. **Every number says what it is and how old it is.** Live scores show
   their source and age, are marked delayed after 30 seconds and taken
   down after 2 minutes. A game is final only when the source says so.
7. **A hard daily budget.** The live Worker stops at 30,000 requests a
   day and the page falls back to the kickoff clock, so Bear Down cannot
   use up the allowance the merge gate and other Workers share.
8. **The static site keeps working with no live feed at all.** That is
   the self-hosted seat: finals from nflverse through the build, and the
   kickoff clock in the page.
9. **The paid live API stays gated** as the
   [roadmap](../roadmap.md#later-a-paid-live-predictions-api) says. This
   decision removes one of its reasons to wait (live updates fit the
   free plans at today's size) but not the others, and the paid API
   never resells a score from an unlicensed source.

## The live score source (Jim, 2026-12-06)

Jim chose "ESPN shown, keyed API checks" on the decision card for this
plan: the page shows scores from ESPN's public scoreboard, polled about
every 10 seconds and named on the page, and a free keyed API
double-checks finals. This widens his 2026-12-05 sign-off of ESPN from a
cross-check to display. The seats are in the plan under
[Live score sources](../plans/2026-12-real-time.md#live-score-sources).
Phase 2's first step still reads both vendors' own terms and limits, and
brings Jim the keyed vendor to sign off (it is a new vendor) and anything
in ESPN's terms that changes the picture. The other options were a
keyed API alone ($0, slower), no in-game scores ($0) and a paid
licensed feed (hundreds of dollars a month).

## ESPN dropped (2026-12-12)

Phase 2 read the vendors' own terms. ESPN.com's Terms of Use are
[Disney's](https://disneytermsofuse.com/english/), which forbid
accessing, monitoring, copying or extracting their products "using a robot,
spider, script, or other automated means", including to build "any
collection of data". A poller of ESPN's scoreboard does exactly that, so
ESPN is out, for display and for checks alike: we never use a source
against its own terms (Jim, 2026-12-12: "If option 2 breaks terms why
would we even consider it"). ESPN offers no approved embed either: its
developer center is gone and its scoreboard pages only allow ESPN, ABC
and Disney sites to frame them, and a frame would bring Disney's trackers
onto our page. NFL.com is out for the same reason: its terms allow only
"individual non-commercial and informational purposes".

**BALLDONTLIE is the live source (Jim, 2026-12-12).** After the survey in
the [plan](../plans/2026-12-real-time.md#live-score-sources), Jim chose
BALLDONTLIE's free plan ("Lets do it"): its own terms allow display with
no approval or credit, it costs \$0 with no card, and one poller every 15
seconds stays under its 5 requests a minute. It has no game clock or
possession on the free plan. No second keyed source checks finals for
now: finals still reach the guide only through nflverse in the build, which
is the check. A paid second seat (TheSportsDB at \$20 a month, or
BALLDONTLIE's own \$9.99 plan) is Jim's call if one is ever needed.

## Cost at scale

Scale here is fans as well as projects, because the only thing shared is
the Cloudflare account's daily allowances. The working is in the
[plan](../plans/2026-12-real-time.md#cost-at-scale).

| Scale | Money | What binds | Build effort |
| --- | --- | --- | --- |
| Now (about 30 projects, up to about 40 fans at once) | $0 | The live Worker's own cap: 30,000 of the account's 100,000 Workers requests a day | Phase 1 in this PR, then about 2 to 3 PRs a phase |
| 5x (about 150 projects, about 200 fans at once) | $0 | Polling no longer fits the cap; push (phase 5) is needed | Phase 5 brought forward |
| 100x (about 3,000 projects, about 4,000 fans at once) | $0 up to about 30,000 visits a game day with push; then Workers Paid at $5 a month, Jim's call | Durable Object duration and the account's request allowance | A decision on Workers Paid |

## Downsides

- The live source is unlicensed and undocumented, and can change or block
  us; the page then falls back to what it does today.
- A script can spend the account's request allowance through the live
  Worker until Bear Down is on its `jimhillr.com` subdomain, where a rate
  limiting rule can stop it.
- An estimate the next simulation contradicts costs trust, which is why
  it is labeled, scored first and never changes a pick.
- Bear Down gains a backend to run: health endpoints, a load eval, a
  threat model entry and an isolation guide.
- Until phase 3, hourly rebuilds redeploy unchanged data on quiet hours.
