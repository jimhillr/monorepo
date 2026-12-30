# Product API endpoints (`docs/api.toml`)

Every product API lives at `api.<product>.jimhillr.com`, and **every
endpoint on it declares exactly one access category** in the product's
`docs/api.toml`
([cost decision 0005](decisions/0005-product-api-access-and-endpoint-revenue.md)).
`cost api-check` reads every such file in the audit and fails on any
finding, so an endpoint can't ship without a category, or with one its
data sources forbid.

## The three categories

| Category | Who may call it | Without access | Money |
| --- | --- | --- | --- |
| `site-only` | Only the product's own site, with a valid site pass (Turnstile, then a signed 12-hour pass). The one answer a page opens with needs none, a few times per address ([below](#the-first-answer)) | `403 site_only`. Never 402: it can't be bought | None. No price, `pay_to` or shares |
| `monetized` | The product's own site with a site pass (free to us, shadow-billed), or anyone who pays for the call by HTTP 402 | The shared 402 body; third parties pay from the first call | A price of at least $0.001, its own `pay_to` address, every payment booked to this endpoint, upstream shares declared |
| `flags` | Only the product's own site: its edge Worker over a service binding, or its pages with a site pass or the product's own sign-in token. Answers the caller's flag states and nothing else; `preview` states only for a verified previewer (Cloudflare Access) or a user the management app put in preview | `403`. Never 402 | None. No sources, price, `pay_to` or shares |

Use `flags` for the one endpoint, `/v1/flags`, that tells the product's site which feature flags are on for this visitor ([standards decision 0018](../../standards/docs/decisions/0018-feature-flags.md); Jim, 2026-12-13: "we can just have flags behind the standard API design and create a third option which is flags"). The flag store is bound only to the API Worker.

Pick `site-only` when any source's terms forbid serving the data to third
parties (`api_resale = false`, such as BALLDONTLIE), or when the data is
only meant for the product's own pages. Pick `monetized` only when every
source allows it, and only past the revenue plan's phase 5 gates (outside
demand, the facilitator signed off, an offline wallet, a tax view).

There is no `public` (open to anyone, free) category. Jim keeps every
endpoint gated for now (Bear Down's track record, 2026-12-13); adding one
needs his decision, and a source with `api_resale = false` could never use
it.

## The first answer

**A visitor check never comes before the first answer**
([cost decision 0007](decisions/0007-first-answer-before-the-visitor-check.md),
[PERF-304](../../performance/docs/rules.md)). The small answer a page opens
with has `first_answer = true`, and gives each client (an IP address, or an
IPv6 /64) a few answers with no site pass: `unchecked_per_hour` and
`unchecked_per_day`, sized from the page. A browser needs one per network
every 12 hours, because the check then runs behind the page and earns it a
pass. Bear Down's is 12 an hour (six screens, each opened twice) and 60 a
day. Past it, or while most of the API's daily cap is spent, the answer is
`403 site_only` and the page runs the check first. `pay_gate` counts it
([`Clients::unchecked`](../../pay/gate/src/limits.rs)). Everything after the
first answer needs a pass.

## What isn't listed

Health and version paths (`/livez`, `/readyz`, `/startupz`, `/healthz`,
`/infoz`, `/version.json`) and the pass mint (`POST /v1/pass`) are not
product endpoints: every API Worker answers them, they serve no product
data, and they are never listed.

## Format

```toml
# bear_down/docs/api.toml
host = "api.bear-down.jimhillr.com"   # always api.<site>
site = "bear-down.jimhillr.com"

[[source]]
name = "balldontlie"                     # unique in the file
terms = "https://www.balldontlie.io/terms"  # or license = "<SPDX id>"
terms_updated = "2026-10-20"             # as the terms show it
read = "2026-12-13"                      # last read first-hand
api_resale = false                       # may third parties get it from us?
notes = "Section 6: no substitute feed, paid or free."

[[endpoint]]
path = "/v1/live/scoreboard.json"
access = "site-only"                     # or "monetized" or "flags"
sources = ["balldontlie"]                # empty: only our own data

[[endpoint]]
path = "/v1/live/first"
access = "site-only"
sources = ["balldontlie"]
first_answer = true                      # a page opens with it
unchecked_per_hour = 12                  # per client, with no site pass
unchecked_per_day = 60

# A monetized endpoint also needs:
# price_micro_usd = 1000                 # $0.001, the floor
# pay_to = "0x..."                       # its own address, from Jim's wallet
# [[endpoint.share]]
# payee = "nflverse"
# percent = 10
# why = "voluntary, Jim's choice"
```

## The check

`cost api-check` (in `mise run //:audit`; the commands are under "Dev
commands" in the root [AGENTS.md](../../AGENTS.md)) prints each finding
as `error[API-00N] <project>/docs/api.toml: ...` and exits 1 on any.

| Rule | Fails when |
| --- | --- |
| API-001 | The file doesn't parse: above all an endpoint with no `access`, or one that isn't `site-only` or `monetized`. |
| API-002 | `host` isn't `api.<site>`. |
| API-003 | A path doesn't start with `/`, is listed twice, or is a health, version or pass path. |
| API-004 | An endpoint names a source with no `[[source]]`, a source is listed twice, has no `terms` or `license`, or its terms were last `read` more than a year ago. |
| API-005 | A `monetized` endpoint serves a source with `api_resale = false`. |
| API-006 | A `monetized` endpoint has no `price_micro_usd` of at least 1,000, or no `pay_to`, or shares its `pay_to` with any other endpoint in any product. |
| API-007 | A `site-only` endpoint has a price, `pay_to` or shares. |
| API-008 | An endpoint's shares add to more than 100%, or a share has 0% or no `why`. |
| API-009 | A `flags` endpoint names a source, has a price, `pay_to` or shares, or isn't at `/v1/flags`, or a product has more than one. |
| API-012 | A `first_answer` endpoint isn't `site-only`, or lacks `unchecked_per_hour` and `unchecked_per_day` (above 0, the hour's no more than the day's), or an endpoint that isn't one has them. |

API-010 and API-011 are kept for the to-dos below.

Still to come: matching each Worker's routes against its file (API-010,
[issue](../issues/api-routes-match-registry.md)), and what one open page
needs (API-011, [issue](../issues/api-page-need-limits.md)).
