- Actor: web
- Audit: live-ux
- Target: cookbook

# Cookbook live-ux audit through the web lens, 2026-11-29

The web actor checks that every site is found, readable by agents and fast
([web.md](../../../standards/docs/web.md)). This is its first look at the
cookbook's public site, <https://jimhillr-cookbook.pages.dev>.

## Since last look

First run of the web actor on any target, so there is no earlier report to
compare with. The cookbook's open web issue,
[web-standard-public-recipes.md](../../issues/web-standard-public-recipes.md),
was filed on 2026-11-28 and is not started.

## Scope

- **Live site.** The audit sandbox's network policy blocks
  `jimhillr-cookbook.pages.dev` for curl and the browser, so the live site
  was read through a web fetch tool: `/`, `/recipe/1`, `/robots.txt`,
  `/sitemap.xml`, `/llms.txt`, `/version.json` and
  `/this-page-does-not-exist`. That tool shows status, content type and the
  head tags, not the raw bytes.
- **Local release build.** `dx bundle --platform web --release` (dx
  0.7.10, `main` at `6f0590f`) of `cookbook/web`, served the way Pages
  serves a site with no `404.html`: real files as they are, `index.html`
  with 200 for every other path, and the `/*` rule of `_headers` applied.
  Its `index.html` matches the live one (the same doubled title).
- **Walk.** Playwright on a phone (Pixel 7) and a desktop (1366 by 900),
  light and dark: `/`, `/recipe/100`, `/plan/20`, `/recipe/400` and
  `/no-such-page`, plus the phone menu and every page with JavaScript off.
  axe 4.10 (WCAG 2 A and AA, best practice) on each page.
- **Lighthouse** 12.8 mobile runs (one each) on `/` and `/recipe/100`,
  served with gzip, not Cloudflare's brotli, so timings are a lab guide.
- **Code.** `web/index.html`, `web/Dioxus.toml`, `web/public/_headers`,
  `web/src/main.rs`, the components, `data_md/build.rs` and the release
  profile in `Cargo.toml`.

Screenshots (phone and desktop, light and dark, the menu and JavaScript
off) are in the audit inbox folder, not in this repo.

## Findings

1. **Every path answers 200 with the app shell (WEB-105, WEB-106, WEB-206).**
   Live, `/robots.txt`, `/sitemap.xml`, `/llms.txt`, `/version.json` and
   an unknown path all return the same `text/html` page with 200, since the
   build has no `404.html`. Lighthouse finds 14 errors reading that HTML
   as `robots.txt`; the site has no `/version.json` for deploy
   introspection. Locally `/recipe/400` ("Invalid Day") and `/no-such-page`
   are 200 too.
   Issue: [web-shell-answers-every-path.md](../../issues/web-shell-answers-every-path.md).
2. **The first load downloads the whole book (WEB-302, WEB-303, WEB-304).**
   `data_md/build.rs` compiles all 365 recipes and 53 plans into the
   wasm: 1,764,672 bytes, about 593 KB brotli, and about 606 KB with the
   JavaScript, over the 600 KB budget. Lighthouse mobile: performance 78 on
   `/` and 55 on `/recipe/100`, LCP 4.7 s and 5.2 s, TBT 130 ms.
   Issue: [web-move-recipes-out-of-wasm.md](../../issues/web-move-recipes-out-of-wasm.md).
3. **Recipe pages shift on phones (WEB-303).** CLS 0.53 on `/recipe/100`
   (limit 0.1), all attributed to `body`; the home page is 0. Likely cause:
   the sidebar starts visible and a `use_effect` hides it after the first
   render on narrow screens.
   Issue: [web-recipe-layout-shift-on-phones.md](../../issues/web-recipe-layout-shift-on-phones.md).
4. **Title `CookbookCookbook` on every page, and no description (WEB-101).**
   Seen live and locally: `dx` joins the `Dioxus.toml` title to the one in
   `index.html`. No route sets its own title or `meta description`.
   Issue: [web-duplicate-page-title.md](../../issues/web-duplicate-page-title.md).
5. **Two `h1` per page and no `main` (WEB-204).** The header's "Cookbook"
   is an `h1`, and routes render into `div#content`. axe:
   `landmark-one-main` and `region` on every page, on both viewports and
   both color schemes. Lighthouse's accessibility score is still 100.
   Issue: [web-one-h1-and-main-landmark.md](../../issues/web-one-h1-and-main-landmark.md).
6. **No cache headers (WEB-305).** `_headers` sets no `Cache-Control`;
   Lighthouse flags 10 resources in `uses-long-cache-ttl`.
   Issue: [web-cache-headers.md](../../issues/web-cache-headers.md).
7. **Blank until the wasm runs (WEB-201, WEB-306).** With JavaScript off
   every page's body has no text; FCP is 2.6 s on mobile (budget 1.8 s).
   No wasm or font preload.
   Issue: [web-paint-before-wasm.md](../../issues/web-paint-before-wasm.md).

## Smaller notes

- **WEB-307.** The release profile has `opt-level = "z"`, `lto` and
  `codegen-units = 1`, but not `panic = "abort"`, and `strip =
  "debuginfo"` rather than `true`; `Cargo.toml` explains why `strip = true`
  breaks wasm-bindgen. `panic = "abort"` is worth a measured try with item 2.
- **The header shows "Authentication service unavailable"** in red on
  every page when Auth0 can't be reached (it can't from the sandbox). A
  public reader sees an error before any recipe. The sign-in is due to go
  ([remove-public-sign-in.md](../../issues/remove-public-sign-in.md)).
- **Content quality, for the cookbook actor.** `/recipe/100` is "mexican
  Style zucchini Smoothie": lowercase cuisine, a smoothie made of chicken,
  zucchini and quinoa, tagged `beverage`. This is generated filler, and
  since the content is the product it deserves a requirements-reality look.
- No horizontal scroll at 412 px or 1366 px, no small tap targets except
  the "Back to Home" text link on the error pages, and the phone menu sets
  `aria-expanded` correctly. Dark mode renders.
- No PostHog request was seen on `localhost`, as `public/posthog.js`
  intends (production host only).

## Already tracked

- Prerendering, Open Graph, canonical URLs, JSON-LD, `.md` copies,
  generated `sitemap.xml`, `robots.txt` and `llms.txt`:
  [web-standard-public-recipes.md](../../issues/web-standard-public-recipes.md).
  Findings 1 and 7 are the cheap first steps before it.
- The 404 page's `Attempted to navigate to: [...]` dump and emoji-only
  recipe labels: [not-found-debug-dump.md](../../issues/not-found-debug-dump.md).
- No `standards/web.toml` entry and no Lighthouse CI:
  [phase 1](../../../standards/issues/web-standard-phase-1-site-list.md),
  [phase 2](../../../standards/issues/web-standard-phase-2-lighthouse-ci.md).
- The public sign-in button:
  [remove-public-sign-in.md](../../issues/remove-public-sign-in.md).

## Not checked

- Live timings, headers and brotli sizes, since the sandbox can't reach the
  site; the numbers above come from a local build.
- Real-user Core Web Vitals (WEB-301): Web Analytics data wasn't read.
- Lighthouse's Agentic Browsing category (WEB-207): 12.8 doesn't have it.
- The management app (`/manage`), which is in open MRs and not on `main`.
- Signed-in flows, since Auth0 is blocked from the sandbox.
