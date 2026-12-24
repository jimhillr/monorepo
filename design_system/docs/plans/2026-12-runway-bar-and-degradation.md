# Plan: the runway bar and graceful degradation

Started 2026-12-13 from Jim's request (quoted in full in
[design_system 0004](../decisions/0004-runway-bar-and-graceful-degradation.md)):

> I envision a tiny bar at the top of the header that shows our runway.
> If it's red the app might go down any minute. If green, good to go for
> awhile ... Based on runway metrics we need to slow down or throttle our
> systems and when someone gets throttled or blocked we inform them of
> the situation and link to sponsorship or money pages.

Status: **proposed**, for Jim's review with the decision. Jim answered its money question on 2026-12-13: only money in hand counts, so every bar is red today, and degradation modes follow capacity (see the decision). The rules are
in [degradation.md](../degradation.md). The work is one issue file per
phase, under the epic "Runway bar", in the folders named below.

## Goal

- Every person using any of our apps can see, at a glance and without
  being tracked, whether the app is fine for a while or may stop soon,
  and can find out why and how to help.
- No app falls over at a free limit or budget: it slows its optional
  parts first, then rate-limits, and always keeps its essentials up.
- Everyone who is slowed or refused hears it from us, in plain words,
  with links to the app's money page and the sponsor portal.

## How the level is made

```mermaid
flowchart LR
  subgraph repo["Repo files"]
    actuals["standards/money/actuals.toml"]
    runwayToml["standards/money/runway.toml<br/>(low_months)"]
    override["standards/money/health.toml<br/>(Jim's manual levels)"]
    deg["&lt;product&gt;/docs/degradation.toml"]
  end
  subgraph jobs["Daily scheduled jobs (existing)"]
    money["cost money<br/>runway.json"]
    usage["All Free Tier Usage<br/>+ Billing check"]
    health["cost health"]
  end
  actuals --> money
  runwayToml --> money
  money -->|"suite money signal"| health
  usage -->|"per-product capacity, projected"| health
  override --> health
  health -->|"one report per product"| build["Every deploy of the product's API<br/>(daily refresh: phase 4b)"]
  build --> origin["Product's own API<br/>GET /v1/health (site-only, same for all)"]
  deg --> build
```

`cost health` writes one report per product, which stays inside our
systems:

```json
{
  "product": "bear_down",
  "level": "critical",
  "mode": "conserve",
  "money": { "level": "critical", "status": "out", "months": 0 },
  "capacity": [
    { "meter": "workers_requests_day", "used_pct": 58, "projected_pct": 74, "level": "watch" }
  ],
  "override": null,
  "as_of": "2026-12-13T06:00:00Z"
}
```

The product's API holds that report and gives the bar less of it
([decision, amendment of 2026-12-24](../decisions/0004-runway-bar-and-graceful-degradation.md#amendment-the-data-comes-from-each-products-api-jim-2026-12-24)):

```json
{ "level": "critical", "mode": "conserve", "money": { "level": "critical" }, "capacity": [{ "level": "watch" }], "as_of": "2026-12-13T06:00:00Z" }
```

The bar uses `level`, which half made it (`money.level` or the capacity meters) and `as_of`; servers use `mode`, which follows capacity only; the rest is for
pane and the evals. Nothing in it is about a person.

## What a person sees

```mermaid
stateDiagram-v2
  [*] --> unknown: no answer, or a report older than 3 days
  unknown --> good
  good --> watch: money under low_months, or a meter at 70% projected
  watch --> critical: money under 1 month, a meter at 90% projected, or a cap hit
  critical --> watch: back under the line
  watch --> good: back under the line
  critical --> paused: vendor cap stops our code
  paused --> critical: cap resets (00:00 UTC for daily limits)
```

| Level | Bar | Explainer opens with | Mode |
| --- | --- | --- | --- |
| `good` | Green strip | "Bear Down is running well and sponsors cover its costs." | normal |
| `watch` | Yellow strip | "Bear Down is running low on its free hosting or its money, so a few extras run less often." | conserve |
| `critical` (money) | Red strip | "Bear Down costs more to run than sponsors give, and its maker pays the difference for now. It stays free." | by capacity |
| `critical` (capacity) | Red strip | "Bear Down may stop for a while soon. It keeps your account and your data safe either way." | shed |
| `unknown` | Neutral strip | "Bear Down is free and stays free." | normal |
| paused | Red strip and a notice in the page | "Bear Down reached today's free hosting limit. It's back at 00:00 UTC." | paused |

Every explainer then says the app is free and stays free, that
sponsorships support the whole suite of apps, and links "Where the money
goes" (`/money`, prerendered) and "Sponsor" (the portal, once it takes
money). Jim reviews the words and the look on the preview sheet before
any app ships it.

## A request under pressure

```mermaid
sequenceDiagram
  participant P as Person's browser
  participant A as api.<product>.jimhillr.com Worker
  participant K as Product KV (hourly level, phase 4)
  P->>A: GET /live-scores
  A->>K: mode (cached 60 s in the isolate)
  alt normal or conserve mode, or feature essential
    A-->>P: 200, x-jimhillr-health: watch
    Note over P: bar turns yellow, page polls less often
  else shed mode and feature standard, route bucket empty
    A-->>P: 429, Retry-After: 60, shared body
    Note over P: notice with /money and sponsor links
  else shed mode and feature optional
    A-->>P: 503, Retry-After, shared body
  end
  Note over P,A: Paid x402 calls skip the runway check (DEG-101)
```

## Phases

Each phase is one issue file (epic "Runway bar"), $0 unless it says
otherwise, and lands in its own PR.

| Phase | Issue | What | Effort |
| --- | --- | --- | --- |
| 1 | [design_system](../../health/) (done) | `design_system_health` crate: levels, thresholds, modes, the health report's reader and the response body helpers (reusing `pay402`'s type once it exists), with tests | 1 session |
| 2 | [cost](../../../cost/docs/health.md) (done) | `cost health`: money in hand only (Jim's answer), capacity per product from the usage and billing jobs, `health.toml` overrides, one report per product | 1 to 2 sessions |
| 3 | [design_system](../../README.md#runway-bar-and-graceful-degradation) (done) | `RunwayBar`, the explainer, health tokens in every theme, the no-JS CSS version, the preview sheet with screenshots for Jim; `Runway` and `FundingBanner` move onto it | 1 session |
| 4 | [cost](../../../cost/docs/health.md#how-it-reaches-each-app) (done, Blue Eel) | `GET /v1/health` on the product's own API, which gets a fresh report with each deploy (Jim, 2026-12-24: an API, not a file) | Half a session |
| 4b | [operate](../../../operate/issues/runway-bar-daily-health.md) | Refresh each API's report daily from the job engine, with the capacity meters, so the level is at most a day old | 1 session |
| 5 | [design_system](../../issues/runway-bar-phase-5-degradation-check.md) | `docs/degradation.toml` format and a `chores degradation` check for DEG-102, DEG-103 and DEG-106 | 1 session |
| 6 | [design_system](../../issues/runway-bar-phase-6-server-throttle.md) | Server side: the `x-jimhillr-health` header, per-route and per-pass limits, 503 and 429 with the shared body, an hourly level in each product's KV (its token scope declared under IAM, Jim approves) | 1 to 2 sessions |
| 7 | [bear_down](../../../bear_down/issues/runway-bar-adopt.md), [sparkhill](../../../sparkhill/blue_eel/README.md#runway-bar) (done) | First adopters: Bear Down (live-score polling conserves first) and Blue Eel (proves the bar adds no tracking); other apps get their own issues as they adopt | Half a session each |

Phases 1 and 2 can run in parallel; 3 needs 1; 4 needs 2 and 3; 6 needs
1 and the product API hosts (cost 0005); 7 needs 3 and 4.

## Evals

- **Bar present**: every adopted app's prerendered pages contain the bar
  with a level and an accessible name (a site check).
- **No tracking**: the bar and notices make no request except one
  `GET /v1/health` to the product's own API (browser test with a network log).
- **No surprise caps**: no product hit a vendor cap without at least a
  day at `watch` first (read from the history of daily reports).
- **Essentials**: in shed mode, each `essential` route in
  `degradation.toml` still answers 200 (local `wrangler dev` test; never
  load anything Cloudflare runs, PERF-201).

## Cost at scale

The table is in [the decision](../decisions/0004-runway-bar-and-graceful-degradation.md#cost-at-scale):
$0 a month at 1,000, 5,000 and 100,000 MAU per product, and at 100,000
the degradation is what keeps the apps partly up past the Workers free
cap until Jim decides whether to pay for more.

## Downsides

In the decision. The one to watch first: a red bar that people read as
"broken". The words and the look go past Jim before any app ships them.
