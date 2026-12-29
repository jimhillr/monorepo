# cost 0006. A site-only API gives each caller what one page needs, pushes instead of being polled, and has no switch a script can flip for everyone

- Status: Proposed; accepted by Jim's approval of the pull request that adds it
- Amended: 2026-12-24, [a busy home and a small bar](#amendment-2026-12-24-a-busy-home-and-a-small-bar)
  and [a reload keeps its pass](#amendment-2026-12-24-a-reload-keeps-its-pass)
- Date: 2026-12-23
- Asked by: Jim (project thread, 2026-12-23 04:46 UTC: "I think our
  turnstile solution is the wrong solution if it can be spoofed. Anything
  that is not real traffic from our website needs to be blocked or
  deferred to the 402x flow. I think we could even rate limit anything
  pretty drastically since our website only needs a handful of requests
  per minute, so we know what our site needs, so set the rate limit just
  above that." And 04:47 UTC: "We aren't querying BALLDONTLIE directly in
  our api are we. I thought we had a cron that queried it and we cache the
  results for our API.")
- Plan: [Site-only API protection](../plans/2026-12-site-only-api-protection.md)
- Builds on: [cost 0005](0005-product-api-access-and-endpoint-revenue.md)
  (product API access, the site pass, the edge rule)
- Changes: cost 0005 point 3.5 and point 12 (how a site pass is rate
  limited), and point 7 of
  [bear_down 0015](../../../bear_down/docs/decisions/0015-live-data-apart-from-the-simulation.md)
  (the hard daily budget)
- First case: Bear Down's live scores on `api.bear-down.jimhillr.com`

## Jim's questions, answered from the code

**Do fans' requests reach BALLDONTLIE?** No. One Durable Object,
`Scoreboard`, is the only thing that calls BALLDONTLIE: every 15 seconds
while a game is on, on its own alarm, and it sleeps otherwise
(`bear_down/live/src/glue.rs`, `alarm`; `schedule.rs`). It keeps one copy
of the scores. Every fan read is answered from that copy. It is an alarm
and not a Cron Trigger, but it works the way Jim described: one poller,
one cached file. A million fans cause the same 4 BALLDONTLIE calls a
minute as one fan.

**So why can a request cost money?** Because Cloudflare bills the request
itself, served or refused. The account is on Workers Paid, which has no
hard spending limit. Past the included use, a request that reaches the
Worker costs $0.30 a million, and one that also reaches the Durable Object
costs $0.15 a million more
([limits.toml](../../../standards/radar/limits.toml), checked 2026-12-22;
Durable Object price read on Cloudflare's pricing page 2026-12-23). Today
every read also writes one row (the day's count), which is $1.00 a million
past 50 million a month. One fan watching a three-hour game makes 720
reads: about $0.0003. It is tiny, as Jim expected. Only a request the edge
blocks before the Worker runs is free.

**Then what was the problem?** Not the bill. The daily cap was. It was
one count shared by everyone (30,000 a day), a site pass was the only
thing a caller needed to spend it, and a pass is free to anything that can
run our page. So one script could spend the whole cap in about four hours
and every fan saw "paused until midnight"
(the bear_down risk audit of 2026-12-23, finding 1, in
[PR 1964](https://github.com/jimhillr/monorepo/pull/1964)). Our protection was the outage.

**Is Turnstile the wrong tool?** It is the right tool for one job and was
being used for two. No check on an anonymous web page can prove "this is a
real person in a real browser on our site": the page is public, so
anything that runs it, a headless browser included, gets what the page
gets. Turnstile, hCaptcha, device attestation and fingerprinting all only
raise the price of pretending, and the last two cost fans' privacy.
Turnstile's job is to turn away plain scripts, cheaply and privately. The
mistake was to let a pass, once given, spend something shared. The fix is
not a better bouncer. It is to make sure that getting in buys a caller
only what one fan gets.

## Threat model

Who we defend against, what they want, and what stops them after this
decision. "Client" is one IP address, or one IPv6 /64.

| # | Who | Wants | Stopped by |
| --- | --- | --- | --- |
| 1 | A plain script (curl, a bot framework without a browser) | Scores as a data feed; or to flood | No pass: `403` in the Worker with no Durable Object call. Flood: the edge rule blocks the IP before the Worker runs. A new edge rule drops calls that don't carry a browser's own headers, also before the Worker runs |
| 2 | A script driving a headless browser, one address | A free feed of BALLDONTLIE's data, which their terms forbid us to offer | It gets a pass, as any fan does. The pass works only from the address that got it, and that client gets what a small bar gets: 30 reads a minute, 6,000 a day. That is the page, not a feed |
| 3 | The same, wanting to turn scores off for everyone | The old cap drain | Nothing shared is cheap to spend. The breaker (below) takes 50 clients, each at full speed for over three hours, and once push is in, a spent breaker no longer touches fans who are connected |
| 4 | The same, on many addresses (rented proxies) | To drain the breaker or run up the bill | Bounded per client, so the cost is linear in addresses rented. The breaker caps served reads at about $1.40 a month. Refused calls still bill: see Downsides |
| 5 | A large flood of junk from thousands of addresses | An outage or a bill | Cloudflare's own DDoS protection, which is free and not billed; then the edge rule; then the $5 billing alert and the [runbook](../plans/2026-12-site-only-api-protection.md#if-the-bill-alert-fires) |
| 6 | Another website's page calling our API from its visitors' browsers | Our scores on their site | CORS answers only our origin; Turnstile checks the hostname; `Origin` is checked at the edge and in the Worker |
| 7 | A real fan with many tabs, a sports bar on one router | Scores | Served. Limits are per pass first, and a client's share covers six screens (three until the 2026-12-24 amendment). Past it some screens slow to one read a minute; past the hour's passes a screen has no live scores until the next clock hour. Push removes the read limit, not the pass limit |

What "real traffic from our website" can honestly mean, then: a caller
that loaded our page in something that passes a browser check, from one
address, asking no faster than our page asks. That is what gets scores.
Everything else is refused, and where the data may be sold (not
BALLDONTLIE's), refused with a 402 offer (cost 0005, unchanged).

## Decision

1. **Size every limit from the page, and write the page's need down.**
   Each `site-only` endpoint declares in `docs/api.toml` what one open
   page needs (reads a minute, passes an hour), and the limits are
   derived from it: per pass, the page's need plus half; per client, six
   pages' worth and room for reloads. `cost api-check` fails an endpoint
   without them (API-011). Bear Down's page, measured from its code
   (`bear_down/web/src/main.rs`, `live.rs`, `odds.rs`):

   | What the page does | Its real rate | Limit per pass | Limit per client |
   | --- | --- | --- | --- |
   | Reads the scoreboard while a game is on and the tab is visible | 4 a minute (one every 15 seconds); none when hidden; hourly when no game is on | 6 a minute (was 12) | 30 a minute (12 until 2026-12-24), 6,000 a UTC day |
   | Gets a site pass | 4 to 5 an hour (a pass lasts 15 minutes and is renewed a minute early), and one on every full page load in a new tab (every full page load until 2026-12-24) | n/a | 60 an hour (12 until 2026-12-24) |
   | Reads the odds after a final | At most 6 per page visit, minutes apart | Inside the 6 a minute | Not counted per client |
   | Loads (pass, scores, odds, and a CORS preflight for each) | 6 requests in the first seconds | n/a | Edge rule: 20 in 10 seconds, kept |

   6,000 a day is two screens through a whole Sunday of games (10.5 hours
   each), or six screens through one game (about 4 hours). Past a limit
   only that caller is told to slow down (`429`), or that its day is done;
   nobody else notices.
2. **A pass works only for the client that got it.** The pass payload
   gains a keyed hash of the client (HMAC under the pass key, 8 bytes), and
   a call from another address is refused. A pass can no longer be earned
   in one place and spent from many. The address itself is never stored:
   the Worker keeps nothing, and the hash rides inside the pass, which
   lives only in the page's memory. A phone that moves from Wi-Fi to
   mobile data gets a `403` once and the page fetches a new pass, as it
   already does.
3. **Per-client counts live in memory, under a daily random salt**, as
   [PR 1964](https://github.com/jimhillr/monorepo/pull/1964) builds them
   (`bear_down/live/src/clients.rs`): no address kept, nothing written,
   gone at midnight UTC. They move into `pay_gate` so every product API
   uses the same code.
4. **No shared count that one caller can spend. The cap becomes a
   breaker for the bill only.** A ceiling on served reads stays, because
   Cloudflare has no spending limit and Jim's rule is a hard cap: 300,000
   a UTC day, which holds the worst month to about $1.40 (PR 1964's
   working). With decision points 1 and 2 it takes 50 clients at full
   speed for over three hours to reach it, where it took one. Past 80%
   every page is slowed to one read a minute, as today. The breaker counts in memory
   and writes its count once a minute, not on every read.
5. **Push the scores; polling becomes the fallback.** The page opens one
   WebSocket to the `Scoreboard` Durable Object (the Hibernation API) and
   the object sends the file after each poll of the source. A visit costs
   one request instead of 240 an hour, and sending to a connected page is
   not billed. Rules:
   - The connection needs a valid pass, bound to the client (point 2),
     sent in `Sec-WebSocket-Protocol` because a browser can't set
     `Authorization` on a WebSocket. `Origin` must be the site.
   - At most 6 open sockets a client and 30 connects an hour; 20,000
     sockets in all (a Durable Object holds 32,768). A socket closes after
     an hour and the page reconnects with a fresh pass.
   - The page sends nothing. A socket that sends anything is closed, since
     incoming messages are what Cloudflare bills.
   - A hidden tab closes its socket, as a hidden tab asks nothing today.
   - **The breaker counts connects and fallback reads, never pushes.** So
     once the breaker is spent, connected fans keep their scores. The
     switch a script could flip for everyone is gone, not just harder to
     reach.
   - Polling stays for browsers where the socket fails, at point 1's
     limits.
6. **Refuse as early and as cheaply as possible.** In order:
   - **Edge, free, before the Worker runs:** the zone's per-IP rule stays
     at 20 requests in 10 seconds for every API host (cost 0005 point 14).
     It is a flood stop, not the sizing tool: its only free period is 10
     seconds and a page load is 6 requests at once, so three devices
     starting at kickoff need 18. A new WAF custom rule blocks calls to an
     API host that lack what every browser sends on a cross-site `fetch`
     (`Origin` of the site, `Sec-Fetch-Site: same-site`). A script can
     forge these, so it is a filter, not the guard; it makes lazy floods
     cost nothing.
   - **Worker, no Durable Object call:** no pass, a malformed pass, or a
     pass for another client is refused in the Worker. The Worker checks
     the tag itself with the keys it reads from the object at most once a
     minute.
   - **Durable Object:** only a valid pass from its own client, inside
     its limits, costs a Durable Object request.
7. **Turnstile stays, in Managed mode.** The widget changes from
   Invisible to Managed, Cloudflare's recommended mode: it stays out of
   sight for most visitors and asks for a click only when it sees signs of
   automation. Invisible never asks, so it can only pass or fail. No
   CAPTCHA puzzle for ordinary fans, no fingerprinting of our own, no
   sign-in wall.
8. **Site-only data never gets a 402.** For data we may sell, a caller
   without a site pass is offered the paid pass (cost 0005 points 10 to
   13, unchanged). BALLDONTLIE's terms forbid a feed "whether you charge
   for access or provide it for free", so its endpoints answer `403`.
   Jim's "blocked or deferred to the 402 flow" is exactly the two
   categories `site-only` and `monetized`.
9. **[PR 1964](https://github.com/jimhillr/monorepo/pull/1964) is
   reworked and lands as phase 1.** It already has the right structure
   (per-client counts, no stored addresses, the audit's report). Its
   numbers change to point 1's: 6 a minute per pass, 12 a minute and
   6,000 a day per client, 12 passes an hour, the 300,000 breaker kept,
   the edge rule left at 20. The saved rework patch set 6 reads a minute
   per client, which would cut off a second screen in the same house; a
   client gets three pages' worth instead. It lands before Sunday
   2026-12-27. Closing it would leave the one-script off switch live for
   another game day.

## Options

Money is a month, at Now. Effort is Claude Code sessions.

| Option | Money | Stops the one-script off switch | Stops a feed | Fans hurt | Effort |
| --- | --- | --- | --- | --- | --- |
| A. Leave it: one shared 30,000 cap, 12 a minute a pass | $0 | No | Barely | Everyone, when it is drained | 0 |
| B. PR 1964 as opened: 300,000 cap, 3,000 a day a client | $0, at most about $1.40 | Mostly: needs 100 addresses | No: a client can still read 12 a minute a pass on many passes | A second screen at home on a long Sunday | Done |
| C. Drop the cap, rely on the $5 billing alert | $0, open-ended | Yes | No | None | 1 |
| **D. This decision: limits from the page, client-bound pass, breaker for the bill only, push (recommended)** | $0, at most about $1.40 | Yes, fully once push is in | Yes: a caller gets one household's worth | Past six screens behind one address, some slow to once a minute; past 60 passes in an hour, some lose scores until the next clock hour | About 9 over five phases |
| E. Sign-in required for live scores | $0 to 25,000 users on Auth0 Free | Yes | Yes | Every fan needs an account; Bear Down has none | 6 or more |
| F. Check the pass at the edge (WAF HMAC), or Bot Management | Pro plan about $25 a zone, or Enterprise | Yes, and refused calls are free | Yes | None | 2; over the $10 Cloudflare budget, and the key would sit in OpenTofu state (rejected in cost 0005) |

## Vendor seats

| Capability | SaaS A | SaaS B | Self-hosted | Change here |
| --- | --- | --- | --- | --- |
| Browser check before a pass ([vendor register](../../../reliability/docs/vendors.md) row 21) | Cloudflare Turnstile, free: `designed`, now Managed mode | hCaptcha or Friendly Captcha free plans: `named` | A sign-in pass for products with sign-in: `named`. New: a proof-of-work puzzle of our own in `pay_gate` (a few seconds of CPU per pass): `named`. It proves no browser, but with client-bound passes and per-client limits it prices each pass, which is all the check has to do | The seat's port stays `siteverify`-shaped: a token in, a yes for this site out |
| Limits per caller | Cloudflare's zone rate limiting rule (flood stop): `on` | None needed: the rule moves with the host | Our own per-pass and per-client limits in `pay_gate`, inside the Worker: `on` after phase 1. They work on any host | The limits that matter are ours, not a vendor's |
| Push | WebSocket from a Cloudflare Durable Object | Any host that holds WebSockets (the page speaks plain WebSocket and our own file format) | Polling the same file, which every host can serve: `on` | The fallback is the vendor-neutral seat |

## Consequences

- `pay_gate` gains the client-bound pass, the per-client counts and the
  page-need limits; Bear Down's live Worker is the first user and Blue
  Eel's API the second.
- `docs/api.toml` gains each site-only endpoint's page need; `cost
  api-check` gains API-011.
- Bear Down's risk model (BEAR-T7, BEAR-T11), `privacy.toml` and user
  guide say: a keyed hash of the address is inside the pass and in memory
  for the day, never stored; Turnstile may show a checkbox.
- `infra` gains one WAF custom rule per zone with an API host, built from
  the products' `docs/api.toml`, and the Turnstile widget's mode.
- Bear Down decision 0015 point 7 now reads: a breaker for the bill,
  never a shared budget fans compete for.
- The bring-forward trigger for push in
  [live-push-and-game-detail](../../../bear_down/issues/live-push-and-game-detail.md)
  ("half the daily cap on two game days") goes: push is phase 4 of this
  plan, on its own issue file.

## Downsides

- **A patient scraper with a real browser still reads our page.** Nothing
  on a public page stops that, and this decision doesn't pretend to. It
  gets one address's worth, which is not a substitute data feed.
- **Refused requests still cost $0.30 a million when they pass the edge
  rule.** One address held to the edge rule's 2 a second costs at most
  about $0.05 a day; 100 addresses flooding all month would be about
  $150. No Worker-side cap can stop that, because the Worker has already
  run. The stops are Cloudflare's DDoS protection, the $5 alert and the
  runbook. Checking the pass at the edge would end it and needs the Pro
  plan (option F).
- **People who share an address share a limit.** A sports bar or an
  office behind one IPv4 address gets six screens at full speed and the
  rest once a minute, until push (6 sockets a client, and no per-read
  limit to hit). Past 60 new passes in an hour (more than about 12
  screens, or many reloads) a screen has no live scores until the next
  clock hour, push or not. Six screens also use up the day's 6,000 reads
  in about four hours, and then that address has none until midnight UTC. Phones on mobile data mostly have their own IPv6 /64.
- **Managed mode may show a fan a checkbox.** Rarely, but Invisible never
  did.
- **Push is new code on the hot path**: reconnects, a deploy dropping
  every socket at once, and one more thing to load-test. Polling stays as
  the fallback for that reason.
- The breaker can still be spent by about 50 rented addresses in a little
  over three hours (over eight before the 2026-12-24 amendment). Until push
  lands, that pauses polling fans for the rest of the UTC day. After push it pauses only new connects and fallback polling.

## Cost at scale

Fans are what scale here. Polling figures are a regular-season month
(about 6 game days); push figures count connects, since pushes are free.
Included a month on Workers Paid: 10 million Worker requests (about 1.1
million used by other projects), 1 million Durable Object requests,
400,000 GB-seconds of Durable Object time.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (5 products, up to about 40 fans at once) | $0. About 200,000 reads a month by polling, about 10,000 requests with push. Worst case under attack: about $1.40 of served reads (the breaker), plus refused floods (Downsides) | Durable Object requests: 20% of 1 million by polling, 1% with push | About 9 sessions: 1 (rework PR 1964), 2 (`pay_gate`), 1 (edge rule and widget mode), 4 (push), 1 (`api.toml` and API-011) |
| 5x (25 products, about 200 fans at once) | $0 with push. By polling alone about $0.10: 1 million reads, the edge of the included Durable Object requests | Durable Object requests by polling; nothing with push | About 1 session per new site-only API (declare the page's need, bind `pay_gate`) |
| 100x (500 products, about 4,000 fans at once) | $0 to about $1 with push: about 30,000 visits a game day, a few requests each; the object awake about 70 hours a month is 32,000 of the 400,000 included GB-seconds. Polling alone would be about 23 million reads, about $7 to $10, and would hit the breaker every Sunday, so push is required here | Sockets on one Durable Object: 4,000 of 20,000. Past about 15,000 fans at once the scoreboard needs a second object per region | A second scoreboard object, about 2 sessions, only if it is ever needed |

## Questions for Jim

None open. Approving the pull request accepts points 1 to 9, including
Managed mode for Turnstile and reworking PR 1964 rather than closing it.

## Amendment 2026-12-24: a busy home and a small bar

The speed audit of 2026-12-24 found that 12 new passes an hour was too
few. This decision said a fourth screen behind one address only slows
down. It didn't: an open page needs a new pass every 14 minutes, and every
full page load takes another, because the pass lives only in the page's
memory. So a home with three or four screens, or one fan reloading often,
used up the hour's passes, and the next screen to need one had no live
scores until the next clock hour.

| Limit, per client | Was | Now | Sized for |
| --- | --- | --- | --- |
| New site passes a clock hour | 12 | 60 | Six open screens (up to 5 each, 30) and 30 page loads |
| Reads a minute | 12 | 30 | Six screens at 4 a minute, and a reload of each |
| Reads a UTC day | 6,000 | 6,000 | Unchanged: six screens for about 4 hours, four for about 6, two for a whole Sunday |

Six is a busy home (four screens) or a small bar, the same number as may
hold a pushed connection. The limit per pass (6 calls a minute), the
300,000 breaker and the edge rule are unchanged. The edge rule still
blocks an address for 10 seconds after 20 requests in 10 seconds, so four
or more screens opened in the same few seconds can be held up briefly.
A test plays a four-hour game for both (`bear_down/live/src/clients.rs`).

**What it still doesn't cover: a long afternoon.** The speed audit played
the numbers against the real limit code. Four screens keep their scores
from 18:00 to 24:00 UTC, but five or six use up the 6,000 reads first and
then have none until midnight UTC (up to about 1 hour 45 minutes).
10,800 a day would cover six screens, and would let 28 addresses spend the
breaker instead of 50. The day's limit is Jim's call and stays at 6,000.

**What it gives a script.** Nothing more in a day: 6,000 reads an address,
as before. It can take them faster, so 50 addresses together could spend
the breaker in 3 hours 20 minutes instead of 8 hours 20 minutes. Passes
aren't counted by the breaker: an address asking for every pass it may
have, all month, costs about $0.02 (it was under $0.01).

| Scale | Money a month from this change | What binds |
| --- | --- | --- |
| Now (up to about 40 fans at once) | $0: a refused ask is billed like a served one, and all of it is inside the included use. Worst case under attack by 50 addresses: about $1.40 of reads, unchanged, and about $1.00 of passes (was $0.20), under the $5 alert | Nothing near |
| 5x (about 200 fans at once) | $0 more: by polling alone about $0.10, as before | Durable Object requests, by polling |
| 100x (about 4,000 fans at once) | $0 more: the breaker still holds served reads to about $1.40 | The breaker, until push is on for every page |

## Amendment 2026-12-24: a reload keeps its pass

The pass no longer lives only in the page's memory. As a page goes away it
leaves a pass that is still fresh in the tab's `sessionStorage`, and the
next page load in that tab takes it out and uses it. So a reload spends
none of the hour's passes, doesn't run Turnstile and doesn't wait for it
before the first score (`bear_down/web/src/sitepass.rs`).

- **It isn't there while a page is open.** A duplicated tab copies
  `sessionStorage`, and two pages on one pass would ask 8 times a minute
  against its 6.
- **A kept pass that is refused, or out of calls, is replaced once, at
  once.** Each page load reads the scores and the odds, so a few reloads in
  a minute use up the pass's 6 calls. The page then gets a new pass, as
  every page load did before.
- **What it gives a script.** Nothing: the pass still works only from the
  address that got it, for 15 minutes, inside the same limits, which don't
  change.
- **Cost.** $0 now, at 5x and at 100x: fewer passes are asked for.

## Amendment 2026-12-26: a passed check lasts 12 hours

A pass now lives 12 hours instead of 15 minutes, and the browser keeps it in
`localStorage` instead of handing it from one page load to the next. Jim
chose this on a decision card, 2026-12-26 01:25 UTC.

**Why.** On December 25 a score took 12 seconds to show on Jim's phone, on a
weak signal. On the live page, throttled to 1.6 Mbps, 150 ms and a quarter of
the processor, the app took about 4 seconds to start and Turnstile about 5
more. A fan who looks at the score a few times a game paid for the check on
each visit. Now the first visit of the day on a network pays for it.

- **What it gives a script.** Fewer checks, not more data: one solve buys 12
  hours instead of 15 minutes, from the address that solved it only, inside
  the same limits (6 calls a minute a pass, 30 a minute and 6,000 a day a
  client). Those limits, not the check, bound what a caller can take
  (point 1).
- **What we can't do.** Take back one pass before it expires. Rotating the
  pass key twice ends all of them.
- **Tabs share the pass.** Only a tab on screen asks, so two seldom ask at
  once. A page whose stored pass is out of calls gets a new one, once.
- **Keys.** A key signs for a day and is kept another day, so it outlives
  every pass it signed (tested in `bear_down/live/src/gate.rs`).
- **Privacy.** The browser keeps a random number and a scrambled code of the
  address for up to 12 hours of use. Neither is stored or logged by us.
- **Tried and left out.** Starting Turnstile while the app downloads: the
  check ended about 2 seconds sooner, but the app started about 2 seconds
  later.
- **Cost.** $0 now, at 5x and at 100x: fewer passes are asked for.

## Amendment 2026-12-29: a pass per network, and the first score in one trip

Jim, 2026-12-29: "The eager live scores are still pretty slow on bear down.
Not being able to fetch a small score payload from our API is a bit problem.
We need to establish this pattern and have it non blocking on telemetry and
such."

**Why.** Our API answers in under 0.1 seconds. The wait was in the page: on a
phone at 1.6 Mbps, 150 ms and a quarter of the processor, the app took about
4.2 seconds to start, sent its visit count first, and only then asked for
scores, in up to four trips. And a phone that went between Wi-Fi and mobile
data lost its pass, so it paid for the check again each time.

- **The browser keeps three passes**, one for each of its last networks. A
  refused pass stays for when the fan is back.
- **`POST /v1/live/first`** takes those passes, or a Turnstile token, and
  answers the pass to use with the scores. It is what `POST /v1/pass` and
  `GET /v1/live/scoreboard.json` do, in one request.
- **What it gives a script.** Nothing more. Each pass still works only from
  the address that got it, inside the same limits a pass and a client, and no
  one gets a score without one. So a first visit on a new network still waits
  for the check.
- **The check starts before the app** when a game is on. The amendment above
  left that out because the app started later for it; the score no longer
  waits for the app.
- **Cost.** $0 now, at 5x and at 100x: fewer requests and fewer checks.
