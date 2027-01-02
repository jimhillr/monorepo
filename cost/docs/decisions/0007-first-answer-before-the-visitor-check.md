# cost 0007. The first answer comes before the visitor check, never after it

- Status: Accepted (Jim approved [PR 2401](https://github.com/jimhillr/monorepo/pull/2401)
  and picked 12 an hour and 60 a day on a decision card, 2026-12-29)
- Date: 2026-12-29
- Asked by: Jim (project chat, 2026-12-29 04:22 UTC: "Why are we worried
  about bots in the eager case? Like who cares if a bot queries our cached
  endpoint 4 times in 5 seconds before the bot block is live." 04:23 UTC: "I
  think we need to really think through how we are protecting our endpoints
  if it is causing 4-5 seconds of latency on load. That is just
  unacceptable." 04:27 UTC: "Ssr is probably also a good fix in parallel but
  I want us to optimize everything as much as possible and use ssr as a last
  resort. Without ssr we can use static cdn a lot more which is far less
  expensive at scale.")
- Builds on: [cost 0005](0005-product-api-access-and-endpoint-revenue.md)
  (site-only endpoints, the site pass) and
  [cost 0006](0006-site-only-apis-bounded-per-client.md) (limits sized from
  the page, a pass bound to its client)
- Changes: cost 0006's amendment of 2026-12-29 ("no one gets a score without
  \[a pass\]. So a first visit on a new network still waits for the check")
  and point 4 of
  [PERF-304](../../../performance/docs/rules.md) ("Only a security check may
  come first")
- First case: Bear Down's live scores, `POST /v1/live/first` on
  `api.bear-down.jimhillr.com`
- Built: `POST /v1/live/first` ([live/README.md](../../../bear_down/live/README.md)),
  live since 2026-12-30 ([PR 2411](https://github.com/jimhillr/monorepo/pull/2411))
- Measured: on the live page during a game (2027-01-01 01:35 UTC), three
  first visits on a simulated slow phone showed the score in 1.3 to 1.4 s;
  the check started at about 4.7 s. Jim, the same evening: "The scores seem
  basically instantly on page load..happy with it."

Not legal advice.

## Where the wait comes from

Only one first answer in the repo waits for a visitor check: Bear Down's
live score. Every other API is either behind a sign-in token (Blue Eel, the
admin pages), which adds no check, or takes writes (feedback, sponsor,
telemetry), which are limited per client with no check at all. So this is
one route, and one pattern to settle for the routes that come after it.

On that route a browser with no pass for its network runs Cloudflare
Turnstile, and only then asks for the score. Timed on the deployed page with
a simulated slow phone (1.6 Mbps, 150 ms, a quarter of the processor;
[PR 2390](https://github.com/jimhillr/monorepo/pull/2390)):

| Visit | Score on screen | What it waited for |
| --- | --- | --- |
| Has a pass for this network | 1.3 to 1.4 s | One request |
| No pass (first visit, new network, private window, cleared storage) | About 4 s, if the check takes 2.6 s. On 2026-12-25 the check alone took about 5 s | Turnstile's script, the check, then the request |

Both figures are from a sandbox browser with our API and Turnstile stood in
for, not from a real phone with a real pass. The shape is not in doubt: the
check is 2 to 5 seconds of someone else's script on a weak phone, and it
sits in front of the one thing the fan opened the page for.

## What the check is for, read again

**Amendment, 2026-12-29: the terms changed.** Jim pasted the live page, last
updated 2026-12-20. Section 6 now lets us "publish, display, distribute,
sublicense, sell, or resell Data", including in "sports data APIs and feeds
that compete with BALLDONTLIE". The ban described below is gone, so this
decision is allowed with room to spare. Its limits stay as they are: they
also hold our Cloudflare bill. What the change means for
[cost 0005](0005-product-api-access-and-endpoint-revenue.md) and the check
itself is a [to-do](../../issues/balldontlie-terms-allow-resale.md).

**The vendor's terms, as first read.** BALLDONTLIE's terms (section 6, last updated
2026-10-20) let us use the data in our own site and in the backend APIs that
support it, and forbid one thing: building or running "a sports-data API or
equivalent data feed that serves as a substitute" for theirs, offered to
third parties, "whether you charge for access or provide it for free". The
live page could not be opened from the agent's sandbox on 2026-12-29
(`balldontlie.io` is outside its network), so this was checked against a
search engine's copy of the page, which matches what
[cost 0005](0005-product-api-access-and-endpoint-revenue.md) quoted on
2026-12-13. The to-do's first step is a first-hand read.

The terms ask for a result, not a mechanism. They don't say "bot check".
They say our API must not be something a third party can use in place of
theirs. What makes ours useless as a feed is already written in cost 0006:
"Those limits, not the check, bound what a caller can take." Turnstile only
turns away plain scripts; a script that drives a real browser passes it
today and gets 6,000 reads a day from one address.

**Jim's point holds.** A caller that gets a handful of answers before the
check finishes has not been given a feed. A feed is a stream: every 15
seconds, all game long. What must stay behind the check is the stream, not
the first look.

**Who would bother.** BALLDONTLIE gives anyone a free key with 5 calls a
minute. Nobody builds on a scraped copy of our endpoint when the source is
free. The terms still bind us, so we don't offer a feed. But the check is
there to keep our word, not to hold back a crowd.

## Decision

1. **The first answer needs no pass and no check.** A page with no pass
   that works asks `POST /v1/live/first` with nothing, and gets the scores
   at once. A first visit then costs what a returning visit costs: one
   request. The answer carries no pass.
2. **Each address gets a small number of these: 12 an hour and 60 a UTC
   day.** They are counted like every other limit in cost 0006: per client
   (one IP address or IPv6 /64), in memory, under the day's random salt,
   nothing stored. Sized from the page, as point 1 of cost 0006 requires:
   a browser needs one unchecked answer per network per 12 hours, because
   after it the browser holds a pass. Twelve an hour is six screens in a
   home, each opened twice. It is 1% of the 6,000 reads a day a pass
   already allows that address.
3. **Past its allowance, an address is treated as today.** `403 site_only`,
   the page runs the check and then asks. Nothing breaks; that visitor
   waits as every first visitor waits now. The same happens when the
   client table is full, and when the bill breaker is past 80%, so under
   attack the unchecked door closes by itself and only the checked one is
   left.
4. **The check runs after the score is on screen, and still gates
   everything else.** The page starts Turnstile once the first score is
   painted and the app has started, gets its 12-hour pass, and uses it for
   the next read, due 15 seconds later, and for the pushed connection. A
   caller that never passes the check gets snapshots a few minutes apart,
   never the stream. `GET /v1/live/scoreboard.json`, `/v1/live/socket`
   and the odds routes are unchanged: no pass, no answer.
5. **Unchecked asks must look like our page.** The Worker answers one only
   when `Origin` is the site and `Sec-Fetch-Site` is `same-site`. A script
   can forge both, so this is a filter, as in cost 0006 point 6. CORS still
   answers only our origin, so another website's page can't read it.
6. **Unchecked answers count toward the bill breaker**, like any served
   read (cost 0006 point 4).
7. **The rule for every product API: a visitor check never comes before
   the first answer.** PERF-304's point 4 changes from "only a security
   check may come first" to this:

   | What the endpoint serves | What protects it | Wait it adds to a page load |
   | --- | --- | --- |
   | The same answer for everyone, read by anonymous visitors (scores, odds) | A small unchecked allowance per client for the first answer; a checked pass for everything after | None |
   | A person's own data | Their sign-in token; no visitor check | None |
   | A write from an anonymous visitor (a vote, a note, a checkout) | Limits per client; if a check is ever added, it runs while the person fills in the form, never at page load | None |
   | Data we sell | A paid pass by 402 (cost 0005) | None on our own site |

   A test in each such page holds Turnstile's script back forever, in a
   browser with no pass, and passes only when the first answer still shows.
8. **Static files on the CDN first; rendering on a server is the last
   resort.** Jim, 2026-12-29: "use ssr as a last resort. Without ssr we can
   use static cdn a lot more which is far less expensive at scale." Pages
   stay prerendered at build time and served as static files. Live data
   reaches them by one small request to our API (PERF-304), not by
   rendering the page per request. This goes in the root `AGENTS.md` with
   this decision.

## What a caller can get, before and after

| Caller | Today | After |
| --- | --- | --- |
| A fan, first visit on a network | Score after the check, about 4 s on a slow phone | Score in one request, about 1.4 s; the check runs behind it |
| A fan with a pass | 1.3 to 1.4 s | The same |
| A fan Turnstile wrongly refuses | No score at all | The first score, then "Delayed" |
| A plain script, one address | Nothing | 60 snapshots a day, at most 12 in an hour, if it forges two headers |
| A script driving a real browser, one address | 6,000 reads a day | 6,000 reads a day, and the 60 |
| A script on many rented addresses | 6,000 a day each, up to the breaker | The same, up to the same breaker |
| Another website's page | Nothing (CORS) | Nothing (CORS) |

The only new thing anyone gets is the plain script's 60 snapshots a day. A
live score that updates a dozen times an hour at best is not a substitute
for a scores API.

## Options

Money is a month, at Now. Effort is Claude Code sessions.

| Option | Money | First visit, slow phone | Keeps the vendor's terms | Effort |
| --- | --- | --- | --- | --- |
| A. Leave it: the check before the first score | $0 | About 4 s, more on a weak signal | Yes | 0 |
| **B. This decision: first answer unchecked within a small allowance, the check behind it (recommended)** | $0 | About 1.4 s | Yes: the stream still needs a pass, and an address gets 60 unchecked snapshots a day | 1 to 2 |
| C. Drop Turnstile; limits per client only | $0 | About 1.4 s | Weaker: a plain script at one address could read every 15 seconds all day, which starts to look like the feed. One vendor script fewer on the page | 1 |
| D. Put the score in the page as it is served (rendering at the edge) | $0 now; a Worker request for every page view at scale, where a static file is free | Under 1 s | Weakest: a page can't be limited per client without running a Worker on every view, so anyone could read scores from the HTML as often as they like | 3 or more; Jim: last resort |
| E. A pass that lasts weeks and isn't tied to the address | $0 | About 4 s (the first visit still waits) | No: one pass could be shared by many callers (rejected in cost 0006) | 1 |
| F. Our own proof-of-work puzzle instead of Turnstile | $0 | Seconds of the phone's processor, like today | Yes | 3 |
| G. Check the pass at the edge, or Bot Management | About $25 a zone, or Enterprise | About 4 s on a first visit | Yes | 2; over the $10 Cloudflare budget |

## Vendor seats

No seat changes. The browser check (Cloudflare Turnstile, with hCaptcha or
Friendly Captcha named, and a sign-in pass or our own puzzle self-hosted)
keeps its `siteverify`-shaped port. It moves from in front of the first
answer to behind it, which is also kinder to the seat: when Turnstile is
slow or down, fans now see the score they came for.

## Consequences

- `pay_gate`'s limits gain the unchecked allowance (two numbers and one
  counter per client). Bear Down's live Worker is the first user.
- `bear_down/web/public/first-score.js` asks with nothing when it has no
  pass, and starts the check after the paint instead of before the ask.
- PERF-304 point 4 and its test change (decision point 7). `docs/api.toml`
  gains each endpoint's unchecked allowance beside its page need, and
  `cost api-check` fails a site-only endpoint that has a first answer and
  no allowance.
- Bear Down's risk model (BEAR-T7, BEAR-T14) and
  [live/README.md](../../../bear_down/live/README.md) say what an unchecked
  caller can get.
- Root `AGENTS.md` gains the static-first rule (decision point 8).

## Downsides

- **A plain script gets 60 snapshots a day per address without running a
  browser.** Today it gets none.
- **A shared address shares the allowance.** In a bar where 40 phones use
  one IPv4 address, the first 12 new visitors in an hour get the fast
  path and the rest wait for the check, as all 40 do today.
- **A fan can see one score and then "Delayed"** if Turnstile refuses
  them. Today they see nothing, so it is better, but it is a new state for
  the page to word well.
- **One more counter in the limits**, and one more number to explain.
- **The check now runs beside the app's start.** On 2026-12-26 starting it
  early made the app start about 2 seconds later. The score no longer
  waits for either, and the to-do starts the check only after the app is
  up, since the next read isn't due for 15 seconds.

## Cost at scale

An unchecked answer costs what a checked read costs: one Worker request
and one Durable Object request. It replaces the first checked read, so a
real fan's visit costs the same.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (5 products, up to about 40 fans at once) | $0. Worst case under attack is unchanged: the breaker holds served reads to about $1.40, and unchecked answers count toward it | Durable Object requests, as in cost 0006 | 1 to 2 sessions for Bear Down |
| 5x (25 products, about 200 fans at once) | $0 more | The same | Nothing per product: the allowance is two numbers in `docs/api.toml` |
| 100x (500 products, about 4,000 fans at once) | $0 more. Keeping pages static instead of rendering them (point 8) is what matters here: about 30,000 page views a game day are free as files and would each be a billed request if rendered | The breaker, as in cost 0006 | The same |

## Questions for Jim

One. Approving the pull request accepts points 1 to 8 with **12 an hour and
60 a day** as the unchecked allowance per address. If you want it tighter
or looser, say the numbers; the design doesn't change.
