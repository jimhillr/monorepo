# Blue Eel perf-budget audit, 2026-11-29

- Actor: performance
- Audit: perf-budget
- Target: sparkhill

## Since last look

First run of the performance actor, so there is nothing to compare with.
The numbers below are the baseline the next run compares against.

## Scope

Blue Eel, `sparkhill/blue_eel` as deployed by `sparkhill/blue_eel_cloudflare`
to its Pages project (since retired). No product runs a Worker of its
own (every product is a static Pages site), so the actor took the
top-priority product site; PERF-1xx, PERF-2xx CPU metrics and PERF-701 and
PERF-702 apply to Workers and don't apply here.

The sandbox's network policy refuses `*.pages.dev`, so, like the Blue Eel
live-ux audit the same day, this run built `main` at `b80444a` with
`dx bundle --platform web --release` (dioxus-cli 0.6.3) and served
`dist/public` from `127.0.0.1` the way Pages does: the `_headers` `/*`
block, `index.html` for every path, Pages' default
`Cache-Control: public, max-age=0, must-revalidate`, and brotli for text,
JavaScript and wasm. Main deploys on every push, so this is the deployed
app unless a deploy failed; the real edge's latency and compression were
not measured.

Measured:

- Bundle sizes, raw, gzip -9 and brotli, as built and with the release
  profile PERF-703 asks for.
- Lighthouse 12, performance only, default mobile emulation (simulated
  slow 4G and 4x CPU), three runs each on `/` and `/letter`, for both
  builds (WEB-302 to WEB-304).
- Playwright, 390x844: navigation to Start, Start to the demonstration,
  and the tap on the check button to "Great job!" for b, m, hi, fun and
  have, at 1x and 4x CPU throttling (PERF-301, PERF-302).
- A native release-build timing of `tracing_check::recording_matches` and
  the first parse of the 174 KB `patterns.json` (a throwaway test, not
  committed).

Read: `src/` (patterns, tracing check, practice, canvas JavaScript),
`index.html`, `Cargo.toml`, `Dioxus.toml`, both `mise.toml` files,
`_headers`, `evals.toml`, `docs/requirements.md`, `docs/cost.toml`,
[web.md](../../../standards/docs/web.md) WEB-3xx and the performance
rules (`performance/docs/rules.md`, on branch
`claude/project-thread-6ur7kk`).

| Measure | Budget | `main` | With size profile |
| --- | --- | --- | --- |
| wasm, raw | none | 1,140,322 B | 801,268 B |
| wasm, brotli (dx's `.br`) | | 264,925 B | 216,710 B |
| JavaScript, brotli | | 11,352 B | 11,222 B |
| First load over the wire | 1 MB, 600 KB JS + wasm (WEB-304) | 353 KB, 6 requests | 286 KB, 6 requests |
| Lighthouse score, mobile | at least 90 (WEB-302) | 90-96 | 97-98 |
| LCP | 2.5 s (WEB-303) | **2.73-2.88 s** | 2.40-2.56 s |
| TBT | 200 ms (WEB-303) | 12-269 ms (one cold run over) | 7-46 ms |
| CLS | 0.1 | 0 | 0 |
| FCP | 1.8 s | 0.76-0.85 s | 0.76-0.81 s |
| Check tap to feedback, 1x / 4x CPU | none | 41-47 / 74-110 ms | not measured |
| Navigation to Start, 1x / 4x CPU (local, no RTT) | none | 73-143 / 232-329 ms | not measured |

## Findings

1. **LCP misses its budget** (fix). 2.88 s on `/`, 2.86 s on `/letter`
   against WEB-303's 2.5 s. The LCP element is the home `h1`; 84% of it is
   render delay while the wasm downloads and starts, because `index.html`
   has an empty `<div id="main">`.
   [blue-eel-lcp-over-budget.md](../../issues/blue-eel-lcp-over-budget.md)
2. **Words run off the canvas on a phone** (fix, priority; found while
   timing, outside this actor's lens). On a 342 px canvas the demonstration
   of "have" spans x = -181 to 523, and tracing exactly along it gets "Try
   again!" for "have" and "fun"; at desktop width they pass.
   `fitToCanvas` scales only by height.
   `blue-eel-words-fit-the-canvas.md` (done)
3. **No size profile** (done 2026-12-06). No `[profile.release]`, so
   PERF-703 and WEB-307 were unmet; adding it cuts the wasm 30% raw and
   18% brotli and brings LCP to 2.40-2.56 s. Added in `blue_eel/Cargo.toml`:
   on 2026-12-06's `main` the wasm went from 1,225,073 to 851,045 bytes
   (31% smaller) and 279,860 to 227,650 with brotli (19%), and the tap on
   ✓ to "Great job!" stayed at about 90-130 ms with 4x CPU slowdown.
4. **No requirement or eval holds Blue Eel's speed** (todo, PERF-601).
   "Straight away" has no number; the one budget is a 3 s probe of the
   HTML.
   [blue-eel-speed-requirement-and-budgets.md](../../issues/blue-eel-speed-requirement-and-budgets.md)
5. **The key interaction isn't timed** (todo, PERF-301, PERF-302). The
   check is answered in 74-110 ms at 4x CPU today, with no test to keep it
   there.
   [blue-eel-timed-tracing-check.md](../../issues/blue-eel-timed-tracing-check.md)
6. **The tracing check is quadratic** (todo). `off_share` compares every
   point with every point; 1.5-2.1 ms native for a letter, 16.8 ms for a
   dense "have", so long words on slow phones head for the INP target.
   [blue-eel-tracing-check-scales.md](../../issues/blue-eel-tracing-check-scales.md)

## Smaller notes

- The first load is within WEB-304 with room to spare (353 KB of 1 MB, 6
  of 30 requests), and Lighthouse's score passes on every run; the budget
  miss is only LCP.
- `patterns.json` (174 KB) is parsed on the first demonstration, not at
  start-up (`LazyLock`): 3.8-9.4 ms native, a one-off. Fine as it is;
  worth keeping lazy (PERF-702's spirit).
- `dx bundle` writes `.br` copies of each asset. Pages doesn't serve
  precompressed sidecars; Cloudflare compresses itself, so they are only
  extra uploaded files. Harmless, but the WEB-304 numbers should come from
  what Cloudflare actually sends, which the next run from a host that can
  reach `*.pages.dev` should read.
- One cold Lighthouse run had 269 ms TBT (the wasm compile landing in one
  long task); the other eleven were 7-98 ms. Median-of-three (WEB-302)
  absorbs it.
- `demonstration_js` sends patterns as `JSON.stringify(<array literal>)`
  and the canvas parses them back; a direct literal would skip one
  round-trip. Negligible at these sizes.

## Already tracked

- No cache headers for the hashed wasm and JavaScript (WEB-305):
  `blue-eel-cache-headers.md`, from the Blue Eel live-ux audit (inbox,
  2026-11-29, not yet harvested).
- A blank body until the wasm runs (WEB-306): part of
  `blue-eel-web-standard-agent-files.md`, same audit. Finding 1 adds the
  measured budget miss.
- Lighthouse CI on every PR and deploy (WEB-402):
  [web-standard-phase-2-lighthouse-ci.md](../../../standards/issues/web-standard-phase-2-lighthouse-ci.md).
- Listing the site and its baseline in `standards/web.toml` (WEB-401):
  [web-standard-phase-1-site-list.md](../../../standards/issues/web-standard-phase-1-site-list.md).

## Not checked

- The live deploy: real edge latency, Cloudflare's actual compression and
  headers, because the sandbox can't reach `*.pages.dev`.
- Real phones and Safari; Chromium's emulation only.
- Field Core Web Vitals (WEB-301): Blue Eel is analytics-free, so WEB-302
  and WEB-303 are its only page-speed measures.
- Interaction timings with the size profile, and the Pattern and Freeform
  techniques' timings.
