# Plan: site-only API protection

Started 2026-12-23 from Jim's request in the project thread (04:46 and
04:47 UTC), after the bear_down risk audit found that one script could
pause live scores for every fan:

> I think our turnstile solution is the wrong solution if it can be
> spoofed. Anything that is not real traffic from our website needs to be
> blocked or deferred to the 402x flow. I think we could even rate limit
> anything pretty drastically since our website only needs a handful of
> requests per minute, so we know what our site needs, so set the rate
> limit just above that.

Decision: [cost 0006](../decisions/0006-site-only-apis-bounded-per-client.md),
which holds the threat model, the options, the vendor seats and the
numbers. This plan is how it gets built. It builds on the
[product API access plan](2026-12-product-api-access.md) and doesn't
repeat it.

## Goal

A product's site-only API serves its own page and nothing else that
matters: a caller gets what one page needs, repeat reads cost close to
nothing, and no script can turn the API off for other people or run up a
bill we don't see coming. First for Bear Down's live scores, then as the
shared way every product API works.

## Design

How a read works today, and after this plan.

```mermaid
flowchart LR
    accTitle: How a live score reaches a fan
    accDescr: One Scoreboard object polls BALLDONTLIE and keeps one copy. A fan's page trades a Turnstile token for a pass bound to its address, opens one WebSocket with it, and is sent each new file. A script is blocked at the edge or refused by the Worker.
    V[BALLDONTLIE] -->|4 calls a minute, game windows only| S[Scoreboard object: one poller, one copy]
    P[Fan's page] -->|Turnstile token| W[API Worker]
    W -->|pass bound to the client| P
    P -->|one WebSocket per visit, with the pass| W
    W --> S
    S -->|the file after each poll, not billed| P
    X[Script] -.->|no browser headers, or too fast| E[Edge rules: blocked before the Worker]
    X -.->|no pass, or a pass from another address| W
```

- **One poller, one copy** (already true). Fans never reach BALLDONTLIE.
- **Limits come from the page.** Per pass: the page's need plus half.
  Per client (an IP address or an IPv6 /64): six pages' worth and room
  for reloads (three until 2026-12-24). The numbers for Bear Down are in
  decision point 1.
- **A pass is bound to its client**, so it can't be earned once and spent
  from many addresses.
- **Push.** One connection per visit; the object sends each new file.
  Polling stays as the fallback.
- **The breaker guards the bill only**: 300,000 served reads and connects
  a UTC day, counted in memory. It never counts a push, so it can't take
  scores from a connected fan.
- **Refuse early**: at the edge for free, then in the Worker without a
  Durable Object call, and only then in the object.

### What each request costs

| Request | Today | After |
| --- | --- | --- |
| A read by polling | 1 Worker request, 1 Durable Object request, 1 row written | 1 Worker request, 1 Durable Object request, no write |
| A visit with push | n/a | About 3 requests (pass, connect, one preflight), then nothing for up to an hour |
| A push to a connected page | n/a | Not billed |
| A call with no pass or a bad one | 1 Worker request; a bad pass also 1 Durable Object request | 1 Worker request, or nothing when the edge blocks it |
| A call over the edge rule | Nothing | Nothing |

### Can a connection stay open for an hour, and what does it cost?

Jim asked (2026-12-23 05:02 UTC): "Are we sure holding a connection open
for an hour is possible in a worker and that it doesn't cost more than a
large quantity of requests?" Yes to both.

- **It is what Durable Objects are built for.** The connection is held by
  the `Scoreboard` Durable Object, not by the Worker. The Worker only
  hands the upgrade over and is billed for CPU time, not for how long the
  connection lives. With the WebSocket Hibernation API, Cloudflare keeps
  the connection open even while the object is out of memory. There is no
  one-hour limit: the hour is ours, so the pass is checked again. A
  deploy or a Cloudflare runtime update can drop connections, so the page
  reconnects, with jitter.
- **What is billed** ([Durable Objects pricing](https://developers.cloudflare.com/durable-objects/platform/pricing/),
  read 2026-12-23): requests at $0.15 a million past 1 million a month,
  where a connect is one request and incoming messages count 20 to 1
  (our page sends none); and duration, the time the object is awake, at
  128 MB, $12.50 a million GB-seconds past 400,000 a month. An object
  that is idle and able to hibernate is not billed. Cloudflare's page
  lists no charge for messages the object sends; third-party write-ups
  say outgoing messages are free. Accepting a socket the old way
  (`accept()`) would bill duration for the whole connection, so the
  build must use the Hibernation API and a test must say so.
- **Duration is per object, not per connection.** There is one
  `Scoreboard` object however many fans are connected, and it is already
  awake through every game window because it polls every 15 seconds.
  Push adds no awake time. Even awake all month it would use about
  332,000 GB-seconds, inside the 400,000 included.

One fan watching one three-hour game:

| | Polling (today) | Push |
| --- | --- | --- |
| Worker requests | 732 (720 reads, 12 passes) | About 6 (3 passes, 3 connects) |
| Durable Object requests | 732 | About 6 |
| Rows written | 720 today, none after phase 2 | None |
| Incoming messages billed | n/a | None: the page sends nothing |
| Money, past the included use | About $0.00033 | About $0.000003 |
| Object awake time | The game window, shared by all fans | The same, no more |

So push is about a hundredth of the cost of polling for each fan, and
both are fractions of a cent.

### If the bill alert fires

The cloudflare stack emails Jim when usage charges reach $5
([budget](../budgets/cloudflare.toml)). If live-score requests are the
cause, the steps are, in order, each a small PR to `infra` applied by
Infra Apply and none by hand: lower the edge rule for the API host from
20 to 6 requests in 10 seconds (fans on shared addresses slow down);
then block the API host at the edge for the day (the page falls back to
its kickoff clock, which is the self-hosted seat). Phase 3 adds both as
named switches in `infra` and writes this up as a runbook in `infra`.

## Phases

Each phase is one PR and one thread. Issue files carry the detail.

1. **Limits sized to the page (interim, before Sunday 2026-12-27).**
   Rework [PR 1964](https://github.com/jimhillr/monorepo/pull/1964) to
   decision point 1's numbers and land it: 6 reads a minute per pass, 12 a
   minute and 6,000 a day per client, 12 passes an hour per client, the
   300,000 breaker, the edge rule left at 20 in 10 seconds. (Since
   2026-12-24: 30 a minute and 60 passes an hour, decision 0006's
   [amendment](../decisions/0006-site-only-apis-bounded-per-client.md#amendment-2026-12-24-a-busy-home-and-a-small-bar).)
   Its thread, "Stop scripts from using up live scores", does this. $0.
2. **Client-bound pass and shared limits in `pay_gate`.**
   Done (2026-12-23, [`pay_gate`](../../../pay/gate/)):
   the pass carries a keyed hash of the client, the per-client counts move
   from Bear Down into `pay_gate`, the Worker checks the tag itself, and
   the breaker stops writing a row per read. $0.
3. **Edge filter, switches and Turnstile mode.**
   [api-hosts-edge-site-rule](../../infra/issues/api-hosts-edge-site-rule.md):
   the WAF custom rule for browser headers, the two bill-alert switches
   and their runbook, and the widget in Managed mode. $0.
4. **Push.**
   Built (2026-12-23) and on trial for pages opened with `?push=on`; every
   page gets it with
   [live-push-turn-on](../../bear_down/issues/live-push-turn-on.md). The
   WebSocket from the `Scoreboard` object, the page's side, polling as the
   fallback, the breaker counting connects only. $0.
5. **Every product API.**
   [api-page-need-limits](../issues/api-page-need-limits.md): the page's
   need in `docs/api.toml`, API-011 in `cost api-check`, and
   [api.md](../api.md) rewritten to say it. Blue Eel's API declares its
   own before `api.blue-eel` goes on the edge rule
   ([api-hosts-edge-rate-limit](../../infra/issues/api-hosts-edge-rate-limit.md)).
   $0.

Phases 2 and 3 can run side by side. Phase 4 needs 2.

## Cost at scale

Same working as the decision's
[Cost at scale](../decisions/0006-site-only-apis-bounded-per-client.md#cost-at-scale).

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 5 products with a site, 1 with an API | $0; at most about $1.40 of served reads under attack | Durable Object requests: 20% of 1 million a month by polling, 1% with push | About 9 sessions over the five phases |
| 5x | 25 products | $0 with push; about $0.10 by polling alone | Durable Object requests, by polling only | About 1 session per new site-only API |
| 100x | 500 products | $0 to about $1 with push; polling alone would be about $7 to $10 and hit the breaker | Sockets on one Durable Object: 4,000 of 20,000 | About 2 sessions for a second scoreboard object, only if needed |

## Not verified

- workers-rs 0.9's support for the WebSocket Hibernation API is confirmed
  (2026-12-23): `State::accept_websocket_with_tags`,
  `get_websockets_with_tag` and the `websocket_message`,
  `websocket_close` and `websocket_error` handlers are in the crate, and
  the live Worker pushed to real sockets under `wrangler dev`. A Durable
  Object must be declared with a bare `#[durable_object]`, since
  `#[durable_object(alarm)]` leaves the socket handlers out.
- Cloudflare's Durable Objects docs say outgoing WebSocket messages are not
  charged (read through a web search, 2026-12-23). One game window's bill
  with push on is still to be read
  ([live-push-turn-on](../../bear_down/issues/live-push-turn-on.md)).
- Whether the Free plan's WAF custom rules can read `Sec-Fetch-Site` was
  not confirmed on Cloudflare's docs. `Origin` alone is enough for the
  rule; phase 3 checks.
- Prices: Workers requests from
  [limits.toml](../../../standards/radar/limits.toml) (checked
  2026-12-22); Durable Object requests ($0.15 a million past 1 million),
  time (400,000 GB-seconds included) and the 20-to-1 billing of incoming
  WebSocket messages from Cloudflare's Durable Objects pricing page, read
  through a web search on 2026-12-23. The $1.00 a million for rows
  written is from memory.

## Questions for Jim

None. Approving the pull request accepts the decision.
