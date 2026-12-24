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
   use up the allowance the merge gate and other Workers share. (Changed
   on 2026-12-23: 300,000 a day and a share per client, see the
   [amendment](#amendment-2026-12-23-the-cap-on-workers-paid).)
8. **The static site keeps working with no live feed at all.** That is
   the self-hosted seat: finals from nflverse through the build, and the
   kickoff clock in the page.
9. **The paid live API stays gated** as the
   [roadmap](../roadmap.md#later-a-paid-live-predictions-api) says. This
   decision removes one of its reasons to wait (live updates fit the
   free plans at today's size) but not the others, and the paid API
   never resells a score from an unlicensed source.

## Amendment 2026-12-23: the cap on Workers Paid

The [risk audit of 2026-12-23](../audits/2026-12-23-bear_down-risk.md)
found that a script can pause live scores for every fan: the cap counted
everyone together, a site pass is cheap (Turnstile is invisible), and the
only per-caller limits were on rate, not total. One address holding ten
passes spent the 30,000 in about four hours. The cap's premise had also
gone: the account is on Workers Paid since 2026-12-15, with no daily
limit. Where the text above differs, these win.

- **The cap is 300,000 requests a UTC day** (`live/src/budget.rs`),
  sized so the worst month stays under the Cloudflare budget's $5 alert
  ([cost/budgets/cloudflare.toml](../../../cost/budgets/cloudflare.toml)).
  The worst month is the cap spent on all 31 days: 9.3 million served
  files, each one Worker request, one Durable Object request and one row
  written. Against Workers Paid's included 10 million Worker requests
  (about 1.1 million a month already used by the other projects' declared
  usage), 1 million Durable Object requests and 50 million rows written a
  month, that is about 0.4 million Worker requests at $0.30 a million
  and 8.4 million Durable Object requests at $0.15 a million: about $1.40.
  Durable Object duration doesn't grow with the count: a busy day keeps
  the one object awake either way. 300,000 is 1,250 fan-hours of
  15-second asking, and past 80% every page slows to once a minute.
- **Limits sit just above what the page needs** (Jim, 2026-12-23: "we
  know what our site needs, so set the rate limit just above that"). The
  page reads once every 15 seconds, 4 a minute. One site pass gets 6 calls
  a minute (`live/src/gate.rs`, was 12). One client, an IP address or an
  IPv6 /64, gets 30 files a minute, 6,000 a UTC day (two screens
  through a 10.5-hour Sunday, 2% of the cap) and 60 new site passes an
  hour (`live/src/clients.rs`): six screens, a busy home or a small bar,
  with room for reloads. (Until 2026-12-24 it was 12 files a minute and 12
  passes, and a home with three or four screens ran out of passes: [cost
  decision 0006's amendment](../../../cost/docs/decisions/0006-site-only-apis-bounded-per-client.md#amendment-2026-12-24-a-busy-home-and-a-small-bar).)
  Too fast gets `429 slow_down`; past its day that client alone is told `paused` until
  midnight UTC. Neither costs budget. Spending the cap now takes about 50
  addresses for over three hours, not one. The zone's edge rule stays at
  20 requests in 10 seconds: a page load is 6 at once, and two devices starting
  together must not be blocked. [Cost
  decision 0006](../../../cost/docs/decisions/0006-site-only-apis-bounded-per-client.md)
  is the longer-term design. Its phase 2 is in: a pass works only from
  the client that got it, the Worker refuses a bad one without a Durable
  Object request, and the cap's count is written at most once a minute
  instead of on every read. Push is next.
- **Addresses are never kept.** The `Scoreboard` Durable Object counts
  the first 16 bytes of SHA-256(salt, address), in memory only, with a
  random salt made each UTC day and never stored. At most 100,000 clients
  are counted (about 5 MB); past that a new one is served uncounted and
  only the cap holds.

### Cost at scale

| Scale | Money | What binds | Build effort |
| --- | --- | --- | --- |
| Now (about 30 projects, up to about 40 fans at once) | $0: a normal Sunday is about 35,000 requests, inside Workers Paid's included use | Nothing near: the cap is 10 times a busy Sunday | This PR |
| 5x (about 150 projects, about 200 fans at once) | About $0.10 a month: about 200,000 files on a Sunday, past the 1 million included Durable Object requests a month | Durable Object requests | None more |
| 100x (about 3,000 projects, about 4,000 fans at once) | At most about $1.40 a month: the cap holds it | The cap itself, about 1,250 fan-hours a day, so fans see slower updates and then `paused` on a busy Sunday | Push, or one shared copy of the file per update ([live-push-and-game-detail](../../issues/live-push-and-game-detail.md)) |

Durable Object prices here are from Cloudflare's pricing page as last
read, not re-checked on 2026-12-23 (the page was out of reach from the
sandbox); Workers request prices are from
[limits.toml](../../../standards/radar/limits.toml), checked 2026-12-22.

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
