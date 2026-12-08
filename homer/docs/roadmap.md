# Homer roadmap

Written 2026-11-28 from Jim's ask:

> Can we add to homers product roadmap a web ui? As a cli I don't think
> it's very useful

The mission and vision are in [mission.md](mission.md). The work is issue
files in [`../issues/`](../issues/), with the epic notes in
[`../issues/README.md`](../issues/README.md). How the web UI gets listing
data without costing money or breaking the RapidAPI rule is
[decision 0001](decisions/0001-web-ui-data-source.md) (accepted
2026-11-29: one shared key in a Worker secret, with a hard cap).

## Where it stands (2026-11-28)

homer is a Rust CLI: give it an address and your preferences and it prints
the house's details from Zillow (through RapidAPI's free plan), a match
score and each criterion it misses, as text or JSON. It runs by hand only;
a quota file stops it before the free plan's limit. `src/main.rs` was split
into `zillow`, `evaluate` and `report` modules (#960); table-driven scoring
(#962) and showing the address Zillow matched (#921) are open PRs. It has
requirements HOME-001 to HOME-006, evals against a mock of the API, and a
user guide. It has no users besides Jim and no web presence.

## Product roadmap

### Now

The web UI, epic "Web UI", phases 1 and 2. Both work without any lookup,
so they don't depend on decision 0001.

1. **A shared core** ([issue](../issues/web-ui-core-crate.md)): scoring and
   the report move into `homer_core`, which the CLI and the browser share.
2. **Score a house by hand on the web**
   ([issue](../issues/web-ui-manual-scorer.md)): `homer.jimhillr.com` (the
   Pages project `jimhillr-homer`), where you set your must-haves once,
   type a house's facts and see what it meets and misses. Preferences stay
   in your browser.

### Next

1. **Look a house up by address**
   ([lookup cap](../issues/web-ui-lookup-cap.md),
   [lookup](../issues/web-ui-shared-key-lookup.md)): type an address and
   homer fills in the facts from Zillow. No RapidAPI account is needed:
   the site uses one shared key that never leaves Cloudflare. Lookups are
   capped below the free quota and a few a day per visitor, and when the
   cap is reached the page says when they come back and offers manual
   entry. Every listing links back to Zillow.
2. **A shortlist to compare houses** ([issue](../issues/web-ui-shortlist.md)):
   save the houses you score and compare them side by side, sorted by
   match.
3. **Feedback and a findable site**
   ([issue](../issues/web-ui-feedback-and-site-checks.md)): the in-app
   feedback and support path (decision 0020) and the web standard's search,
   agent and speed rules (decision 0028).

### Later

- Weighted preferences ("price matters more than square feet") and a score
  out of 100 instead of a count (no issue yet).
- More criteria Zillow already returns: lot size, year built, HOA fees, days
  on market (no issue yet).
- A shareable link that carries someone's preferences, so a couple can use
  the same must-haves (no issue yet).
- A promotion review toward homer's own domain once it meets the product
  lifecycle gates (decision 0029, proposed) (no issue yet).

## Technical roadmap

### Now

- **Workspace with `homer_core`, `cli` and `web`**
  ([issue](../issues/web-ui-core-crate.md)): `homer_core` has no network or
  file code and builds for `wasm32-unknown-unknown`; the quota rules take
  plain header values so the browser can apply them too.
- **Finish the open CLI work first**: the
  [table-driven criteria](../issues/table-driven-evaluate-property.md)
  (#962) and the [matched address](../issues/show-zillow-matched-address.md)
  (#921), so the core crate moves code that is already in its final shape.

### Next

- **Evals for the web app** ([issue](../issues/web-ui-manual-scorer.md)):
  web journeys as requirements, Playwright tests in CI and a production
  eval of the live page, as cookbook has. Lookup evals use a mock of the
  API; no workflow ever uses a real key (FT-002).
- **A capped lookup Function**
  ([cap](../issues/web-ui-lookup-cap.md),
  [Function](../issues/web-ui-shared-key-lookup.md)): a Durable Object
  counts every lookup and refuses at 80% of the free quota, a daily share
  per visitor, a daily share for everyone and a same-origin check keep
  bots from draining it (no Turnstile, which standards decision 0020
  rejected), and the
  Function holds the key as a Worker secret, calls only RapidAPI's Zillow
  host and stores and logs nothing.
- **Public-site security**: `_headers` with a strict CSP, the threat model
  updated from "local CLI" to a public site that holds a secret
  ([issue](../issues/web-ui-manual-scorer.md)).

### Later

- Move to `homer.jimhillr.com` and add its DNS record in `infra` when
  decision 0031's phase 4 reaches homer (no issue yet; that plan files one
  per project).
- Drop the CLI's separate copy of anything the web app proves out, so
  there is one scoring path (no issue yet).

## Cost

Money is the monthly cost to us. 1x is today (Jim, a handful of lookups a
month); 5x and 100x are that many regular users, or that many projects
sharing the Cloudflare account. Limits are in
`standards/radar/limits.toml`.

| Item | 1x | 5x | 100x | Free-tier use |
| --- | --- | --- | --- | --- |
| Cloudflare Pages static site | $0 | $0 | $0 | Static requests are free and unlimited; direct upload uses none of the 500 builds a month |
| Lookup Function and its Durable Object counter | $0 | $0 | $0 | About 3 Worker requests and a few Durable Object calls a lookup: under 1% of the account's 100,000 a day even at 100x users; SQLite Durable Objects are in Workers Free. The same counter enforces the fair-share limits, so there is no Turnstile |
| RapidAPI (Zillow data), one shared key | $0 | $0 | $0 | Every visitor and Jim's CLI share one free quota; the cap stops lookups at 80% of it. Plenty at 1x; at 5x the cap is likely reached part way through some months, at 100x within days, and after that the site is manual entry only until the reset |
| Custom domain | $0 | $0 | $0 | `homer.jimhillr.com` is a subdomain of a domain we already pay for (decision 0031) |
| Claude Code build effort | 6 issues, about 6 to 8 small PRs over several weeks | same | same | A few dollars of the $25 a month budget |

The cap means money never goes up with users; what runs out instead is
lookups. Raising that ceiling needs a new decision (for example letting
visitors add their own key, decision 0001's option A), since a paid plan
is forbidden.

## Downsides

- **Zillow's terms.** The data comes from a third-party RapidAPI listing,
  not Zillow, and Zillow forbids scraping and reuse. homer keeps the exposure
  small (no stored data, no sharing between users, attribution and a link
  back) and keeps manual entry so the app still works if lookup has to go.
  With one shared key, Jim is the API subscriber for every lookup, so that
  exposure sits with him.
- **Lookups run out at scale.** The cap protects the free plan but means
  busy months end in manual entry only; the page says so plainly.
- **The site holds a secret.** A bug in the Function or a log could leak
  the key, and bots could drain the quota. The key stays server side, the
  Function returns only parsed fields and logs nothing, and the per-visitor
  and daily shares limit draining to one day's lookups.
