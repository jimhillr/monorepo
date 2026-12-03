# Blue Eel live UX audit, 2026-11-29

- Actor: blueeel
- Audit: live-ux
- Target: sparkhill

## Since last look

First run of this actor, so there is nothing to compare with. The app has
reached parity with blue.eel.education's features; what this run found is
how it holds up on real screens, keyboards and the web standard, which the
parity work didn't cover.

## Scope

Blue Eel, `sparkhill/webapp` as deployed by `sparkhill/webapp_cloudflare`.
The deployed site (`jimhillr-sparkhill-webapp.pages.dev`) can't be reached
from the audit sandbox (the network policy refuses `*.pages.dev`), so the
run built `main` at `6f0590f` with `dx bundle --release` and served it the
way Pages does: the `_headers` file applied and `index.html` for every
path, since the bundle has no `404.html`. Main deploys on every push, so
this is the deployed app unless a deploy failed.

Walked with Playwright and axe-core 4.10 on an iPhone 13 (portrait and
landscape), an iPad (gen 7) and a 1280x800 desktop: home, letter, word and
capital practice, congratulations and a wrong address; the flow Begin,
Start, a right tracing, a wrong one; the menu and the settings panel by
mouse and keyboard; and turning the device mid-letter. Read `src/` (main,
pages, practice, settings panel, `canvas_js.rs`), `index.html`, the
manifest, `_headers`, the e2e tests, `docs/requirements.md` and
[web.md](../../../standards/docs/web.md).

What works: no horizontal scroll at any size, no console errors (one
wasm-bindgen deprecation warning), every request same-origin, a right
tracing gets "Great job!" and a scribble "Try again!" at every size, the
settings panel closes on Escape while focus is in it, and the first load
is small (265 KB of compressed wasm, 11 KB of JavaScript).

## Findings

1. **Turning the device mid-letter breaks tracing** (fix, priority).
   Portrait to landscape on an iPhone 13 left a 342x446 bitmap shown at
   796x446, running 277 px below the screen, and tracing the letter where
   it was shown got "Try again!". `canvas_js.rs` has no resize handler.
   [blue-eel-canvas-resize.md](../../issues/blue-eel-canvas-resize.md)
2. **The practice page doesn't fit the screen** (fix). Every page scrolls
   (20 px on a phone in portrait); in landscape the writing area is 150 px
   with the beard line cut off; the canvas jumps 7 px when Ready turns
   into ✓. [blue-eel-fit-practice-to-screen.md](../../issues/blue-eel-fit-practice-to-screen.md)
3. **The canvas is blurry on phones and tablets** (fix): no
   `devicePixelRatio` scaling, at ratio 3 on iPhone and 2 on iPad.
   [blue-eel-sharp-canvas.md](../../issues/blue-eel-sharp-canvas.md)
4. **Text contrast fails WCAG AA** (fix): white on the #18B7BE buttons is
   2.45:1, the practice card's text 3.94:1 and 3.51:1 (axe, every page).
   [blue-eel-button-contrast.md](../../issues/blue-eel-button-contrast.md)
5. **The menu and settings panel aren't keyboard-safe** (fix): the menu
   ignores Escape and keeps focus on ☰; Tab leaves the settings panel,
   after which Escape stops working; focus isn't returned.
   [blue-eel-keyboard-menus.md](../../issues/blue-eel-keyboard-menus.md)
6. **One title, a wrong description, no `h1`** on practice,
   congratulations and wrong-page screens; the ✓ button and the canvas
   have no useful names (WEB-101, WEB-204).
   [blue-eel-page-titles-headings.md](../../issues/blue-eel-page-titles-headings.md)
7. **None of the web standard's search and agent rules are met**:
   no robots.txt, sitemap, llms.txt, canonical, Open Graph or JSON-LD, and
   a blank body until the wasm runs (WEB-103 to WEB-108, WEB-201 to
   WEB-206, WEB-306).
   [blue-eel-web-standard-agent-files.md](../../issues/blue-eel-web-standard-agent-files.md)
8. **No cache headers** for the hashed wasm and JavaScript (WEB-305).
   [blue-eel-cache-headers.md](../../issues/blue-eel-cache-headers.md)
9. **No axe check in the Playwright tests**, so findings 4 to 6 could
   come back unseen (WEB-204).
   [blue-eel-axe-smoke-test.md](../../issues/blue-eel-axe-smoke-test.md)

Screenshots are in the audit inbox folder
(`/mnt/project-files/audits/inbox/2026-11-29-blueeel-live-ux-sparkhill/`),
not in the repo.

## Smaller notes

- axe flags `meta-viewport` (critical) because pinch zoom is off. That is
  SPRK-007's choice, so tracing draws instead of zooming; it costs
  low-vision users zoom, which the contrast and size fixes partly make up
  for. Worth a line in the requirement saying the trade-off is known.
- The ☰ and ⋮ buttons are 42x36 and 44x36 px; children's fingers do
  better with at least 44x44.
- "Click start when you are ready to begin." says "click" on touch screens
  and is a lot of reading for a young learner; "Tap Start" would do.
- The console warns "using deprecated parameters for the initialization
  function", from the `dx` 0.6 bundle's wasm-bindgen glue; it goes away
  with a Dioxus upgrade, which is pinned for now.
- [web.md](../../../standards/docs/web.md) says axe runs in the Playwright
  tests per `testing.md`, but `standards/docs/testing.md` doesn't mention
  axe; a `docs-truth` audit of `standards` should pick it up.
- `standards/web.toml` (WEB-401) doesn't exist on `main` yet, so Blue Eel
  has no entry or baseline.

## Already tracked

- A wrong address answers 200 with the app shell (WEB-106): GitLab MR !40,
  stacked on !39, adds `404.html`.
- Moving to `sparkhill-webapp.jimhillr.com`:
  [jimhillr-com-phase-4-move-to-subdomain.md](../../issues/jimhillr-com-phase-4-move-to-subdomain.md).
- In-app help and feedback:
  [user-feedback-phase-6-blue-eel.md](../../issues/user-feedback-phase-6-blue-eel.md).

## Not checked

- The live deploy itself: its headers, its `version.json` and deployed
  SHA, Lighthouse scores and real-network timings, because the sandbox
  can't reach `*.pages.dev`. The next run should, from a host that can.
- Real touch hardware and Safari; Playwright's Chromium emulated the
  devices, and tracings were drawn with mouse events.
- Every letter, word and capital: the flow was checked on b and c only.
- Screen reader output beyond axe and the accessibility names.
