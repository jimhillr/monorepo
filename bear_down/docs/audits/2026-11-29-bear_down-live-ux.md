- Actor: bear_down
- Audit: live-ux
- Target: bear_down

# bear_down live-ux audit, 2026-11-29

Charter: "Make Bear Down useful to a fan of any team, every week of the
season." Rules read: [product-lifecycle.md](../../../standards/docs/product-lifecycle.md),
[web.md](../../../standards/docs/web.md), [evals.md](../../../standards/docs/evals.md).

## Since last look

First run of this actor; there is no earlier report to compare with.

## Scope

- The web page (`web/src/*.rs`, `style.css`, `public/_headers`,
  `Dioxus.toml`), its Playwright tests, `evals.toml`, the user guide,
  `docs/requirements.md` and the deploy config in `cloudflare/`.
- **Not the live site.** `jimhillr-bear-down.pages.dev` was blocked by
  the audit sandbox's network policy (proxy 403), so the walk ran against
  a local `dx bundle --release` build of `main` at `6f0590f`, served as
  static files, with the committed `web/public/rooting.json` (week 12,
  2026, generated 2026-11-26). What Cloudflare adds (compression, the
  `_headers` file, the SPA fallback) is judged from the config, not seen.
- Playwright (pre-installed Chromium) at desktop 1280x800, Pixel 5 and a
  320 px phone, light and dark; axe-core 4.10.2 on each; all three tabs;
  arm A and `?arm=b`; a vote with a note (telemetry stubbed, nothing
  sent); a failed `rooting.json`; JavaScript off; an unknown path.
  Screenshots are in the audit inbox folder, not in this patch.

## Findings

1. **No `lang`, a crate-name title, no description or social tags.**
   axe reports `html-has-lang` (serious) on every viewport; the title is
   `bear_down`; there is no meta description or `og:` tag (WEB-101, 102,
   108). [page-head-lang-title.md](../../issues/page-head-lang-title.md)
2. **Nothing in the HTML.** The served `index.html` has an empty
   `<div id="main">`: with JavaScript off the page is blank, and on a slow
   phone it stays blank until the wasm runs (WEB-201, WEB-306). No
   `robots.txt`, `sitemap.xml`, `llms.txt` or JSON-LD (WEB-105, 202, 205,
   206), and no `404.html`, so Pages will answer unknown paths with the
   app and a 200 (WEB-106).
   [web-standard-public-page.md](../../issues/web-standard-public-page.md)
3. **The wasm is over budget.** 2,242,420 bytes raw, 592,081 gzipped,
   plus a 59 KB JS loader: over WEB-304's 600 KB for JS and wasm. The
   workspace has no size-tuned release profile (WEB-307). Cloudflare's
   Brotli will be somewhat smaller than gzip; measure live once reachable.
   [wasm-size-release-profile.md](../../issues/wasm-size-release-profile.md)
4. **No caching headers.** `_headers` sets security headers only; hashed
   assets aren't `immutable` and HTML isn't `must-revalidate` (WEB-305).
   [cache-control-headers.md](../../issues/cache-control-headers.md)
5. **A very long page on phones.** 14 games make a page about 7,000 CSS px
   tall on a Pixel 5 and 8,250 at 320 px, because every game's full
   explanation (up to six lines) is always open. The first game starts at
   the bottom of the first screen, under the banner and four odds tiles.
   `bear_down/issues/collapse-game-explanations.md` (done)
6. **Vote boxes don't say which game.** 14 groups share the label "Does
   this verdict look right?" with buttons Yes, No, Confusing (WEB-204).
   `bear_down/issues/vote-group-names-game.md` (done)
7. **BEAR-007's "the page says which" isn't met.** No per-game odds
   source in `rooting.json` or on the page; BEAR-007's only eval is a
   ci test of the conversion.
   [show-odds-source.md](../../issues/show-odds-source.md)
8. **Production is never loaded in a browser.** All cd evals fetch
   `/rooting.json`; the four `@smoke` tests never run after deploy
   because `SMOKE_DIR` isn't set and the Playwright config ignores
   `BASE_URL`. A broken bundle would pass every eval.
   [smoke-tests-against-production.md](../../issues/smoke-tests-against-production.md)
9. **Dates, not kickoff times.** "2026-11-29 · 49ers 59% to win": no
   weekday or time, and played games stay listed until the nightly build.
   [friendly-game-times.md](../../issues/friendly-game-times.md)
10. **Two console 404s on every load:** `/favicon.ico` and
    `/archive/index.json`.
    [favicon-and-archive-404.md](../../issues/favicon-and-archive-404.md)

## Smaller notes

- **The charter says any team; the app is Bears only.** The tagline,
  headings, tabs and requirements (BEAR-001 to 011) are all about the
  Bears. Jim asked on 2026-11-28 that fans can pick any team, and a
  project-files screenshot (`bear_down-any-team/chiefs-phone.png`) shows a
  "Your team" picker in progress, but nothing of it is on `main`, there is
  no requirement or issue file for it, and the README and user guide still
  say "for Bears fans". Whoever lands it should add the requirement too.
  Not filed, to avoid duplicating that in-flight work.
- Units mix: the pick says "+1.5% Super Bowl odds" and its explanation
  "1.5 Super Bowl points" for the same number.
- The three-way toggle wraps each label onto two or three lines at 393 px
  and below (screenshots); still usable.
- Vote buttons are 32 px tall: passes WCAG 2.5.8 (24 px) but under the
  44 px touch size most guides suggest.
- The games section has no heading of its own (only `h1` and one `h2` on
  the page), so heading navigation jumps from the Bears' card to "Past
  weeks".
- `web/public/rooting.json` is a committed build output that every deploy
  overwrites; it doubles as the dev fixture. Worth a comment in
  `web/README.md` saying so.
- Standards-level, not bear_down's: `standards/web.toml`, which WEB-401
  and the site list rely on, doesn't exist yet (tracked by
  `standards/issues/web-standard-phase-1-site-list.md`).

What works well: no console errors besides the two 404s, no horizontal
scroll at 320 px, dark mode passes axe color contrast, the error state is
clear ("Couldn't load this week's rooting guide. The server answered
503."), arm A/B and votes send exactly the events the plan describes, and
the guide renders within 300 ms of load locally.

## Already tracked

- Archive not deployed yet: [archive-build-on-deploy.md](../../issues/archive-build-on-deploy.md).
- Canonical link and the move to `bear-down.jimhillr.com`:
  [jimhillr-com-phase-4-move-to-subdomain.md](../../issues/jimhillr-com-phase-4-move-to-subdomain.md).
- Web Analytics beacon not loaded (the CSP allows it, nothing sends it):
  `telemetry/issues/web-analytics-beacon-snippet.md`.
- PostHog session replay: `telemetry/issues/posthog-session-replay-production-web-app.md`.
- Lighthouse CI and the site check: `standards/issues/web-standard-phase-2-lighthouse-ci.md`,
  `standards/issues/web-standard-phase-3-site-check.md`.
- Vote buttons moving to QuickVote:
  [user-feedback-phase-7-quickvote.md](../../issues/user-feedback-phase-7-quickvote.md).

## Not checked

- The live site and its real headers, compression, Core Web Vitals and
  this week's `rooting.json` (network policy blocked the host).
- The past-weeks picker with real archive data (none deployed).
- A playoff week (only the fixture in `web/tests/fixtures/`, which the
  Playwright tests already cover).
- Safari and Firefox.
