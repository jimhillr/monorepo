- Actor: bear_down
- Audit: live-ux
- Target: bear_down

# bear_down live-ux audit, 2026-12-05 (after the reskin)

Charter: "Make Bear Down useful to a fan of any team, every week of the
season." Rules read: [product-lifecycle.md](../../../standards/docs/product-lifecycle.md),
[web.md](../../../standards/docs/web.md), [evals.md](../../../standards/docs/evals.md).
This is a second walk, the morning after the stadium reskin landed
(#1128 design system, #1129 bear_down).

## Since last look

**Better.** Of the [2026-11-29 report](2026-11-29-bear_down-live-ux.md)'s
ten findings, five are done: `lang`, title, description and social tags
(#1110), smoke tests against production (#1120), cache headers (#1126),
collapsed explanations and named vote groups (#1129), and the archive on
deploy. axe now finds nothing on any viewport, light or dark (it found
`html-has-lang` on every one before). The phone page is 5,943 CSS px tall
at 393 px (was about 7,000) and 6,640 at 320 px (was 8,250). The reskin
reads well: a clear masthead, a scoreboard hero, and top picks that stand
out.

**Worse in one place:** the page wasm grew from 2,242,420 to 2,407,634
bytes (597,277 gzipped, plus 14,000 for the JS loader, so 611 KB against
WEB-304's 600 KB). The [size-tuned profile](../../issues/wasm-size-release-profile.md)
in open PR #1140 measures 261 KB gzipped, which fixes it.

Open PRs already cover four more of the old findings: odds source
(#1141), game times (#1146), favicon (#1144) and team colours (#1138).
Still open with no PR: [web-standard-public-page](../../issues/web-standard-public-page.md).

## Scope

- **Not the live site.** `*.pages.dev` is blocked by the audit sandbox's
  network policy, so the walk ran against a local `dx bundle --release`
  build (dx 0.7.10) of `main` at `c1c737f`, served the way Pages serves a
  site with no `404.html` (real files, else `index.html` with 200), with
  the committed week 12 `web/public/rooting.json` (generated 2026-11-26).
- Playwright (pre-installed Chromium) at 1280x800, Pixel 5 and a 320 px
  phone, light and dark; axe-core 4.10.2 (WCAG 2.1 A and AA, best
  practice) on each; all three lists; the masthead scheme toggle and the
  Appearance footer; a vote (telemetry stubbed, nothing sent); a 503 for
  `rooting.json`; `?team=DET`; JavaScript off; the page before the wasm
  arrives; an unknown path.
- Code: `web/src/main.rs`, `data.rs`, `style.css`, `index.html`,
  `public/_headers`, and decision 0002 for the playoff swing.
- Screenshots and `walk.json` are in the audit inbox folder, not in this
  patch.

## Findings

1. **The top pick's playoff number points the wrong way.** On the Super
   Bowl list each pick also shows its playoff swing, always with a `+`.
   This week's #1 game says "Root for the Seattle Seahawks, +1.5% Super
   Bowl odds, +1.4% playoff odds", but the Make the playoffs list says to
   root for the 49ers: a Seahawks win costs the Bears 1.4 points of
   playoff odds. It is the one game this week where the goals disagree,
   and the most-read card on the page. Issue:
   [playoff-swing-says-which-way](../../issues/playoff-swing-says-which-way.md).
2. **Two light/dark controls that disagree.** The masthead ☾ Dark button
   and the footer's **Colours** select change the same thing but don't
   read each other: after ☾ Dark the footer still says "Match system", and
   after Colours: Light the masthead still offers "☀ Light". Issue:
   [one-colour-scheme-control](../../issues/one-colour-scheme-control.md).
3. **"Why it matters" no longer looks tappable.** The reskin's
   `display: inline-flex` on `<summary>` removed its arrow, so on games 3
   to 14 it reads as a heading, and it counts "channels". Issue:
   [why-it-matters-looks-tappable](../../issues/why-it-matters-looks-tappable.md).

## Smaller notes

- **Units.** "+1.5% Super Bowl odds" is percentage points, and the
  explanation below says "1.5 Super Bowl points" for the same number,
  while the banner's "up from 7.8% to 11%" is a level. A fan can read
  "+1.5%" as relative. Same as last time; worth settling with finding 1.
- **Phone layout.** The three-way list toggle wraps "NFC North" onto a
  second row inside its pill, and each vote row wraps "Confusing" onto
  its own line, about 50 px on each of 14 cards. The team picker and the
  Dark button stack, so the content starts about 150 px down.
- **Desktop.** Game cards are 656 px wide under a 788 px hero, so their
  right edges don't line up.
- **The Appearance footer** offers seven design-system themes (Gamey
  8-bit, Stadium, Professional and more) and an "Accessible mode", and
  says "Theme: Chicago Bears" on the Lions' guide. #1138 changes this;
  whether a fan site needs a theme picker at all is a product call.
- **Bundle.** `tokens.css` carries all seven themes (66,602 bytes, 5,606
  gzipped, fine). The deploy holds each font twice (hashed and in
  `design-system-fonts/`), which costs deploy size only; only Barlow
  Condensed 800 is downloaded.
- What still works: the 503 state says "The server answered 503.", no
  horizontal scroll at 320 px, no console errors besides the blocked
  analytics beacon, and the vote sends exactly the documented event.

## Already tracked

- Blank page with JavaScript off and before the wasm runs, and every path
  answering 200: [web-standard-public-page](../../issues/web-standard-public-page.md).
- Wasm over budget: [wasm-size-release-profile](../../issues/wasm-size-release-profile.md) (#1140).
- Kickoff times instead of ISO dates: [friendly-game-times](../../issues/friendly-game-times.md) (#1146).
- Odds source (BEAR-007): [show-odds-source](../../issues/show-odds-source.md) (#1141).
- Favicon and archive 404s: [favicon-and-archive-404](../../issues/favicon-and-archive-404.md) (#1144).
- Team colours: #1138.

## Not checked

- The live site, its real headers, brotli sizes, Core Web Vitals and this
  week's data (network policy).
- Other teams' guides: the local build has no `teams/*.json`, so
  `?team=DET` showed the load error, as expected locally.
- The past-weeks picker with real archive data, and Safari and Firefox.
- Whether tapping the team picker's label opens the list on a real phone
  (in Chromium it focuses the select).
