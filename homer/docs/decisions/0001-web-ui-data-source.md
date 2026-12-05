# 0001. A static web UI that looks houses up with one shared, capped key

- Status: Accepted (Jim chose option B, 2026-11-29); amended 2026-12-05
  to drop Turnstile from the lookup cap, pending Jim's review
- Date: 2026-11-28, accepted 2026-11-29
- Asked by: Jim
- Roadmap: [roadmap.md](../roadmap.md)

## Context

Jim (2026-11-28): "Can we add to homers product roadmap a web ui? As a cli
I don't think it's very useful."

homer today is a CLI that looks a house up through RapidAPI's
`zillow-com1` API on its **free plan only** (AGENTS.md: it "must never cost
money"; no scheduled runs; no workflow may use the key, FT-002). The free
plan gives one subscriber a small monthly request quota (the number is on
the API's pricing page and in the `x-ratelimit-requests-limit` header), and
`src/quota.rs` stops homer before it goes past it.

A web UI changes who sends those requests. Three things constrain it:

1. **The quota is per key.** If the site used one key (Jim's), every
   visitor would spend the same small quota, and since a paid plan is
   forbidden, the site would stop working for everyone within days of any
   real use.
2. **Zillow's terms.** `zillow-com1` is a third-party API on RapidAPI, not
   Zillow's own. Zillow's Terms of Use forbid scraping and reusing its data,
   and its official data feeds (Bridge Interactive, the Zestimate API) are
   approval-only and require attribution and forbid storing or
   redistributing the data. We can't make that exposure go away, but we can
   keep it small: never store Zillow data on a server we run, never show
   one person's lookups to another, always attribute and link back to the
   listing on Zillow, and let each person be the RapidAPI subscriber who
   accepts that API's terms for their own lookups.
3. **Products are separate companies** (decision 0021) and every site lands
   on its own `<name>.jimhillr.com` origin (decision 0031, proposed), so
   homer's site has its own Pages project and origin, and no request passes
   through another product.

## Options

Money is the monthly cost to us. "1x" is today's use (one person, Jim, a
handful of lookups a month); 5x and 100x are that many regular users.
Cloudflare's numbers are in `standards/radar/limits.toml`.

| Option | 1x | 5x | 100x | Free-tier pressure | Build effort |
| --- | --- | --- | --- | --- | --- |
| A. Bring your own key (recommended, not chosen): a static Dioxus site; scoring runs in the browser; a person types listing facts by hand or looks an address up with their own RapidAPI key, kept only in their browser | $0 | $0 | $0 | Pages static requests are free and unlimited. If RapidAPI refuses browser calls (CORS), a Pages Function on homer's own origin forwards each call with the caller's key, about 3 Worker requests a lookup: under 1% of the account's 100,000 a day even at 100x. Each user spends only their own RapidAPI quota. | 6 issue files, about 6 to 8 small agent PRs, a few dollars of the $25 a month Claude budget |
| **B. One shared key in a Worker secret (chosen)** | $0 | $0, but the quota runs out about 5 times as fast | Not possible on the free plan: the quota is gone in days and the only fix is a paid plan, which is forbidden | RapidAPI quota hits 100% at 5x to 100x; Workers stay low | About the same as A, plus a secret, its rotation row and a rate limiter |
| C. Manual entry only, no lookup | $0 | $0 | $0 | None | 3 to 4 PRs; the least useful, since typing every fact is the chore homer exists to remove |

At 5x or 100x as many *projects* on the same Cloudflare account, A still
stays free: static assets don't count against any limit, and its
Function, if it needs one, is a small share of the shared 100,000 Worker
requests a day. The one real shared limit is Pages' 500 builds a month,
which homer doesn't use (it deploys by direct upload).

## Decision

Jim chose option B on 2026-11-29: the site looks houses up with his one
RapidAPI key, held only in a Worker secret. Visitors don't need a RapidAPI
account. Because the free plan's quota is shared by every visitor and a
paid plan is forbidden, the lookup has a hard cap that stops it before the
quota runs out; once the cap is reached, lookups pause until the quota
resets and manual entry keeps working.

Built in this order (the phases in the [roadmap](../roadmap.md)):

1. Move scoring and the report into a `homer_core` crate with no network
   code, so the CLI and the web app share it.
2. Ship a static web app, `homer/web` (Dioxus, like cookbook and cahokia),
   deployed as the Pages project `jimhillr-homer`, on
   `homer.jimhillr.com` once decision 0031 lands. It starts with manual
   entry (option C) so it is useful before any lookup works, and keeps it
   for whenever the cap is reached.
3. Add lookup through a Pages Function, `/api/lookup`, on homer's own
   origin. It holds the key as a Worker secret and adds it to the request
   server side, so the key never reaches a browser.
4. Then the shortlist and comparison.

Rules that come with it:

- **The key lives only in a Cloudflare secret.** Never in git, in OpenTofu
  state, in a browser, in a log or in a GitHub workflow (FT-002 stays: no
  workflow uses the key). Jim puts it there himself once, through a human
  task with a runbook, because RapidAPI has no API to mint a key. It gets
  an entry in `standards/settings.toml` and a row in
  `standards/docs/secret-rotation.md`.
- **A hard cap below the free quota.** One Durable Object (SQLite storage,
  on Workers Free) counts every lookup atomically before the call is made,
  and refuses once the month's count reaches 80% of the free quota, or
  once RapidAPI's `x-ratelimit-requests-remaining` header says 20% or less
  is left, whichever comes first. The cap only stops calls; nothing raises
  it automatically, and only Jim sets it. This keeps the AGENTS.md rule
  that homer "must never cost money" even if the plan were to bill for
  overage.
- **The cap's number comes from RapidAPI.** The quota is whatever
  `x-ratelimit-requests-limit` last said; until the counter has seen that
  header in a month it allows one lookup, which reads it. A checked-in
  file that only Jim changes may set a lower cap, never a higher one.
- **A fair share, without Turnstile.** Standards
  [decision 0020](../../../standards/docs/decisions/0020-user-feedback-and-support.md)
  turned Turnstile down ("loads a script from another site; rate limits
  and tenant budgets first"), so the same Durable Object enforces three
  limits instead (amended 2026-12-05, see below):
  1. **Per visitor:** a few lookups a day (start at 3), counted by a
     salted hash of their IP that is kept only for that day.
  2. **Per day for everyone:** the month's remaining cap divided by the
     days left in the month. A script that rotates IPs can spend at most
     one day's share, and lookups come back the next day instead of being
     gone for the month.
  3. **Same site only:** the Function answers only a `POST` whose
     `Origin` is homer's own origin, with no CORS headers, so other sites
     can't spend the quota from their visitors' browsers.

  When any limit is hit, the page says when lookups come back and offers
  manual entry. Nothing loads from another site, and no vendor or radar
  blip is added.
- **The Function is not a proxy.** It takes only an address, calls only
  `zillow-com1.p.rapidapi.com`'s property endpoint, and returns only the
  fields `homer_core` reads. It stores and logs no address and no listing.
- **Zillow data is not kept.** No Zillow data is stored on a server or in
  the repo beyond test fixtures, no cache of listings, and one visitor's
  lookups are never shown to another. Every listing shown says "Data from
  Zillow via RapidAPI" and links to Zillow.
- No accounts and no database beyond the counter; preferences and the
  shortlist live in the browser and can be exported as JSON.

## Consequences

- homer still costs $0 at any number of users: the cap stops lookups
  rather than paying. The Function and the counter use well under 1% of
  the account's 100,000 Worker requests a day, and a Durable Object on
  SQLite storage is included in Workers Free.
- **Lookups don't scale with users.** At 1x there is plenty of quota. At
  5x the daily share is likely reached on busy days, and at 100x early on
  most days; after that the site is manual entry only until the next day
  (or, once the month's cap is spent, until the quota resets). Raising that ceiling needs a
  new decision (for example option A as a second path), since a paid plan
  is forbidden.
- **Jim is the RapidAPI subscriber for every visitor's lookup**, so the
  Zillow and RapidAPI terms exposure sits with him rather than with each
  user. If either objects, lookup is removed and manual entry stays.
- The site now holds a secret, so its threat model covers the key (theft
  through the Function, logs or a misconfigured route) and quota draining
  by bots, not just a static page.
- CLI use by Jim and the site share one quota. The CLI's quota file and
  the site's counter both read RapidAPI's headers, so each sees what the
  other spent.

## Amendment 2026-12-05: no Turnstile

The homer actor's cost-drift audit found that the lookup cap as accepted
asked for a Cloudflare Turnstile check, which standards decision 0020
rejected and which has no blip on the tech radar, so the cost check
couldn't hold it and it isn't on the approved vendor list
([cost/AGENTS.md](../../../cost/AGENTS.md)). Decision 0020's own answer is
"rate limits and tenant budgets first", so the cap now does that alone: a
per-visitor daily share, a daily share for everyone that spreads the
month's cap over its days, and a same-origin `POST` check, all in the one
Durable Object the decision already has. Bots that rotate IPs can still
spend a day's share, which costs nothing and leaves manual entry working;
Turnstile would come back only as an exception to decision 0020 that Jim
signs off, with its blip and limits added. The cap's number now comes from
RapidAPI's `x-ratelimit-requests-limit` header, since the free plan's
quota isn't recorded in the repo yet.

## Cost at scale

Projects now: 30 (`ls */docs/cost.toml | wc -l`, 2026-12-05), so 5x is
150 and 100x is 3,000. Option B, as if every project ran one capped,
shared-key lookup like homer's. The users table under Options answers a
different question (more homer visitors) and still holds.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 30 | $0: the cap stops lookups rather than paying, and Pages, Workers and SQLite Durable Objects are on Workers Free | RapidAPI's free quota, per key, so it grows with visitors, not projects; on Cloudflare, about 3 Worker requests a lookup, well under 1% of the account's 100,000 a day | 6 web UI issues, about 6 to 8 small PRs once (a few dollars of the $25 a month), then about $0 a month |
| 5x | 150 | $0, for the same reasons | Each project's own RapidAPI key and quota; Worker requests stay under 5% of 100,000 a day even if each project's cap is reached daily | Same build once per project that adopts it; about $0 a month |
| 100x | 3,000 | $0 while Workers requests stay under 100,000 a day; past that, Workers Paid at $5 a month, which the free tiers rule forbids, so lookups would stop instead | Workers requests: 3,000 capped lookups each using its daily share could pass 100,000 a day; the Durable Object free limits (not yet in `limits.toml`) next | Over the $25 a month budget if every project built one; this stays homer-only unless another decision says otherwise |
