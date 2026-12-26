# Cookbook perf-budget audit, 2026-12-19

- Actor: performance
- Audit: perf-budget
- Target: cookbook

## Since last look

This is the performance actor's first look at Cookbook (its only earlier
run was [Blue Eel's](../../../sparkhill/docs/audits/2026-11-29-performance-perf-budget.md)).
The closest earlier numbers are in the
[web actor's live-ux report](2026-11-29-web-live-ux.md) of 2026-11-29.
Compared with those, Cookbook is **worse**:

- The web wasm grew from 1.76 MB to 2.24 MB raw (+27%). Brotli
  compressed it is about the same, 593 KB then and 598 KB now, because
  most of the growth is code.
- The mobile performance score fell from 78 to 49-55 on the home page.
  Recipe pages stayed at 51-55, against 55 before.
- CLS rose from 0 to 0.55-1.67 on the home page and from 0.53 to
  0.55-1.42 on a recipe page. The cause is new: stylesheets now arrive
  only after the wasm runs (finding 1).

None of the seven performance issues the web actor filed on 2026-11-29
has been worked yet.

## Scope

Cookbook's two deployed parts:

- **Public site.** `cookbook/web`, deployed by `cookbook/cloudflare` to
  Pages at `cookbook.jimhillr.com`.
- **Management app.** `cookbook/manage_worker`, a Rust Worker that
  serves `cookbook/manage` as static assets and answers `/api/*`.

The sandbox's network policy refuses `cookbook.jimhillr.com` and
`*.workers.dev`, so nothing was measured from outside and no Workers
analytics were read. Instead this run built `main` at `004ac9d` the way
CI does:

- `web` with `dx bundle --locked --platform web --release` (dioxus-cli
  0.7.10, wasm-opt from binaryen 127).
- The Worker with `worker-build --release` (0.9.0).

The site was served from `127.0.0.1` the way Pages serves it: the
`_headers` `/*` block, `index.html` for every path, Pages' default
`Cache-Control` and brotli at quality 9. The real edge's latency and
compression were not measured.

What was measured:

- **Sizes.** Every built file, raw, gzip -9 and brotli 11, plus the wasm's
  data and code split from `wasm-opt --metrics`.
- **Lighthouse.** Lighthouse 12, performance only, default mobile
  emulation, three runs each on `/`, `/recipe/100` and `/plan/1`
  (WEB-302 to WEB-304).
- **Phone flows.** Playwright at 390x844 with 1x and 4x CPU throttling,
  three runs each: load to the recipe heading, then "Next day", then a
  plan link (PERF-301, PERF-302).
- **Worker load.** oha against the Worker under `wrangler dev`, 10 s at
  10 connections on `/api/health`, on `/api/me` with no token and on
  `/api/me` with a forged token. Subrequests were counted from wrangler's
  local trace store (PERF-101, PERF-107, PERF-402, PERF-701).
- **A trial fix.** A throwaway build with finding 1's fix, run through
  Lighthouse twice per page. It was not committed.

What was read: `web/src` (`main.rs`, `auth.rs`), `web/index.html`,
`web/public/_headers`, `web/Cargo.toml`, the workspace `Cargo.toml`,
`data_md/src/embedded.rs`, `manage_worker/src`, `wrangler.toml`,
`auth_sdk/token_check/src`, `design_system/dioxus/src/lib.rs`,
`evals.toml`, `docs/requirements.md`, [web.md](../../../standards/docs/web.md)
WEB-3xx and [performance rules](../../../performance/docs/rules.md).

| Measure | Budget | Today |
| --- | --- | --- |
| wasm, raw | none | 2,241,913 B (964 KB data, about 1.28 MB code) |
| wasm, brotli 11 | | 598,489 B |
| JavaScript, brotli 11 | | 11,488 B |
| JS + wasm, brotli 11 | 600 KB (WEB-304) | **609,977 B** |
| First load over the wire (brotli 9 server) | 1 MB, 30 requests | 710 KB, 15 requests |
| Lighthouse score, mobile | at least 90 (WEB-302) | **49-55** |
| LCP | 2.5 s (WEB-303) | **4.9-5.6 s** |
| FCP | 1.8 s | **2.7-2.8 s** |
| TBT | 200 ms | 65-186 ms |
| CLS | 0.1 | **0.55-1.67** |
| Load to recipe heading, 1x / 4x CPU (local, no RTT) | none | 174-208 / 628-730 ms |
| "Next day", 1x / 4x CPU | none | 42-82 / 128-170 ms |
| Recipe to plan, 1x / 4x CPU | none | 58-71 / 118-136 ms |
| Worker bundle, gzip | 1 MB (PERF-701) | 193,991 B |
| `/api/health` p95 / p99, local | none | 38 / 46 ms, 421 req/s |
| `/api/me` no token p95 / p99, local | none | 46 / 61 ms, 329 req/s |
| `/api/me` forged token, made-up `kid` | none | **p99 2.06 s, 30 req/s, 1 subrequest each** |

## Findings

1. **Stylesheets load after the wasm, so every page jumps** (fix,
   priority). The nine stylesheets are `document::Stylesheet` links that
   exist only once the app renders, and the built `index.html` has no
   stylesheet link. Lighthouse puts them after the wasm in the waterfall,
   with `<body>` as the shifted node: CLS 0.55-1.67 on all three pages.
   `design_system_dioxus` already has a `static-head` feature, and
   `bear_down/web` already uses `with_static_head(true)`. Cookbook uses
   neither. A throwaway build with both on cut CLS to 0-0.146 and raised
   the score to 67-71. That build was not committed.
   [web-styles-before-wasm.md](../../issues/web-styles-before-wasm.md)
2. **A forged token makes the management Worker call Auth0 every time**
   (fix, priority, in `auth_sdk`). `check` fetches the JWKS for any `kid`
   it hasn't cached, before it looks at the issuer, audience or expiry.
   200 requests with an expired token for another issuer and a made-up
   `kid` caused 201 subrequests. Throughput fell from about 330 to 30
   requests a second, and p99 rose to 2.06 s.
   - Who it affects: the curators, through the free plan's requests and
     Auth0's rate limit. Readers' data is not exposed, so AUD-006 does
     not apply.
   - Where else: the shared crate also guards Blue Eel's management
     Worker.
   `token-check-key-fetch-per-forged-token`, fixed in
   [token_check](../../../auth_sdk/token_check/README.md#what-it-checks).
3. **Every visit runs sign-in discovery** (fix). `render_auth_section`
   builds the `WebAuthProvider` in a `use_effect`, so each page load
   fetches `account.jimhillr.com/.well-known/openid-configuration`. It
   is a second origin in the first second, for every reader, and the
   account button shows an error when the fetch fails.
   [web-sign-in-discovery-on-demand.md](../../issues/web-sign-in-discovery-on-demand.md)
4. **No budget is an eval** (todo). `evals.toml` has no size, Lighthouse
   or load eval (PERF-601), which is how the wasm grew 27% unnoticed.
   - The issue asks for a brotli size ratchet now.
   - It also asks for load evals on `/api/health` and `/api/me` once the
     `load` kind lands.
   [perf-budget-evals.md](../../issues/perf-budget-evals.md)

## Smaller notes

- JS + wasm is 610 KB brotli, 10 KB over WEB-304. The 964 KB data
  segment holds the 365 embedded recipes and 53 plans, which are 597 KB
  of Markdown. `web-move-recipes-out-of-wasm.md` covers that part. The
  code grew too, and it was not measured which crates grew (no
  `twiggy` here).
- WEB-307 asks for `panic = "abort"` and `strip = true`.
  - `panic`: `wasm32-unknown-unknown` already aborts on panic, so
    nothing would change.
  - `strip = true`: the workspace's comment explains why it breaks
    wasm-bindgen.
  - wasm-opt: running it again with `-Oz` saved only 0.07%, so `dx`
    already runs it.
- Every page loads all nine sheets, including `book.css` on the home
  page. They total about 13 KB brotli, which is small.
- Phone flows are quick: no step over 170 ms at 4x CPU once the app is
  up. Cookbook has no requirement with a time in it, so PERF-301 asks
  for nothing yet. `perf-phase-3-flows.md` plans to add one with search.
- The built page title is "CookbookCookbook" and the recipe page has two
  `h1`s. Both are already tracked.
- Fonts ship twice in `dist` (hashed copies and
  `design-system-fonts/`). Only the hashed ones are fetched, so this
  costs disk space, not load time.
- The Worker's JWKS cache is per isolate with a ten-minute TTL. That is
  fine once finding 2 is fixed.

## Already tracked

- [web-move-recipes-out-of-wasm.md](../../issues/web-move-recipes-out-of-wasm.md):
  wasm size and LCP. Today 598 KB brotli wasm, LCP 4.9-5.6 s.
- [web-paint-before-wasm.md](../../issues/web-paint-before-wasm.md):
  FCP 2.7-2.8 s, empty `div#main`.
- [web-recipe-layout-shift-on-phones.md](../../issues/web-recipe-layout-shift-on-phones.md):
  the sidebar shift, still 0.146 after finding 1's fix.
- [web-cache-headers.md](../../issues/web-cache-headers.md): `_headers`
  still sets no `Cache-Control` (WEB-305, PERF-705).
- [web-standard-public-recipes.md](../../issues/web-standard-public-recipes.md):
  prerendering.
- [web-duplicate-page-title.md](../../issues/web-duplicate-page-title.md)
  and [web-one-h1-and-main-landmark.md](../../issues/web-one-h1-and-main-landmark.md).
- [remove-public-sign-in.md](../../issues/remove-public-sign-in.md):
  would also close finding 3.
- Lighthouse CI for every site:
  [web-standard-phase-2-lighthouse-ci.md](../../../standards/issues/web-standard-phase-2-lighthouse-ci.md).
- The `load` eval kind:
  `perf-phase-1-load-eval.md` (landed 2026-12-23, PR 1920).

## Not checked

- **Live traffic.** Latency from outside, real-user Core Web Vitals and
  Workers analytics (PERF-202 to PERF-204, WEB-301) were not checked
  because the hosts are blocked from the sandbox.
- **Startup time.** Worker CPU per request and startup time (PERF-203,
  PERF-702) were not checked. wrangler dev does not report them.
- **Management app bundle.** The `cookbook/manage` Dioxus bundle's size
  and Lighthouse numbers were not measured. It sits behind sign-in, so
  WEB-3xx scores matter less there.
- **Cold starts on Pages.** Not measured.
