# Controlled Chaos live-ux audit, 2026-11-29

- Actor: controlled_chaos
- Audit: live-ux
- Target: controlled_chaos

Charter: make Controlled Chaos fun and playable on phones and desktops.
Rules read: [product-lifecycle.md](../../../standards/docs/product-lifecycle.md),
[web.md](../../../standards/docs/web.md), the README, the
[user guide](../user/README.md), [requirements](../requirements.md) and
`src/`.

## Since last look

First run of this actor; no earlier report.

## Scope

The audit sandbox's network policy blocks `jimhillr-controlled-chaos.pages.dev`
(and the telemetry Worker), so the live site couldn't be loaded. Instead the
web build was made from `main` at `6f0590f` with
`standards/scripts/bevy-release.sh web` (the deploy's own build) and served
locally with the headers from `web/_headers` applied, then walked with
Playwright and Chromium (software WebGL):

- Desktop 1280x800: start screen, a full game by keyboard (Space and 1)
  to game over, both settings, a reload to check they were kept.
- Phone 390x844 at a real 3x ratio (`--force-device-scale-factor`, as the
  README says) by touch: start screen, Start Game, Draw card, attack by
  tapping a card, End turn.
- Phone landscape 844x390 at 3x.
- `prefers-contrast: more` with no saved settings.

Screenshots are in the audit's inbox folder
(`audits/inbox/2026-11-29-controlled_chaos-live-ux-controlled_chaos/` in the
project files), not in the repo.

What worked: the game loads in about 3 s locally, shows no errors in the
console other than the blocked telemetry, takes taps, clicks and keys,
plays a full game to "GAME OVER", keeps the color and accessible
settings across a reload in `localStorage`, starts accessible mode on
under `prefers-contrast: more`, never scrolls sideways, and fits a phone
in landscape with a four-card hand.

## Findings

1. **The battle's result is never shown** (fix, priority). After an
   attack the screen jumps to "Turn over"; the CPU's defending card and
   who won are only in the console log. The player sees Life change with
   no reason. Fixed: the result now stays on screen until the next draw
   (CHAOS-003).
2. **From round 4 there are no choices.** Three starting cards, one draw
   and two cards spent a turn empty the hand by round 4; after that each
   move is forced and every defense is lost. My keyboard game ended
   80 to 80, a draw, in about 50 seconds. This is the biggest gap against
   "fun". [every-turn-keeps-a-choice.md](../../issues/every-turn-keeps-a-choice.md)
3. **Card category colors never reach the screen**, though the README
   and CHAOS-004 say they do. `CardRenderPlugin` draws only `Card`
   entities, which the game never spawns, and the evals test palette
   functions rather than the screen.
   [draw-category-colors-on-cards.md](../../issues/draw-category-colors-on-cards.md)
4. **No way to play again**, and the stale "Phase: Draw | Round: 13 |
   Active: Player 1" line stays on the game over screen.
   [play-again-at-game-over.md](../../issues/play-again-at-game-over.md)
5. **The layout jumps between phases** (about 85 CSS px on a phone), so a
   tap aimed at a card can miss or hit another. One of my scripted taps
   missed this way.
   [steady-layout-between-phases.md](../../issues/steady-layout-between-phases.md)
6. **Touch players are told to press SPACE and 1-4**, and card labels
   carry `[1]` key hints.
   [touch-instructions-without-keys.md](../../issues/touch-instructions-without-keys.md)
7. **On a phone the game uses the middle third of the screen** with
   12 to 16 px text; the start title wraps left-aligned.
   [fill-the-phone-screen.md](../../issues/fill-the-phone-screen.md)
8. **The wasm is 17.5 MB (4.8 MB gzipped)** against WEB-304's 600 KB,
   with all Bevy default features (3D, PBR, glTF, audio) and none of
   WEB-307's size settings or wasm-opt; INFO logs run in production.
   [web-build-size-budget.md](../../issues/web-build-size-budget.md)
9. **The page misses the web standard's basics**: description,
   canonical, robots.txt, sitemap, 404.html, Open Graph, llms.txt,
   JSON-LD, text in the HTML and an accessible name for the canvas.
   [web-standard-page-basics.md](../../issues/web-standard-page-basics.md)

## Smaller notes

- The start screen is black but the game screen is navy in dark mode;
  the light game screen is green. One background would feel like one game.
- The two settings buttons look exactly like Start Game, so the main
  action doesn't stand out.
- Dark is the default even when the browser prefers light
  (`prefers-color-scheme`); only contrast is read from the browser.
- The win reminder at the bottom is 12 px muted text, the smallest on
  screen, though it is the only place the goal is stated during play.
- The user guide's "How to play a game" never mentions that the battle
  result isn't shown; fix the guide with finding 1.

## Already tracked

- Feedback button in the game: `feedback/issues/user-feedback-phase-8-bevy.md`.
- Web Analytics beacon not loaded: `telemetry/issues/web-analytics-beacon-snippet.md`.
- controlled_chaos missing from `standards/web.toml`:
  `standards/issues/web-standard-phase-1-site-list.md`; Lighthouse CI:
  `standards/issues/web-standard-phase-2-lighthouse-ci.md`.
- Smoke script in CI: `deploy/issues/bevy-uat-smoke-in-ci.md`.
- ruzstd advisory through Bevy 0.14:
  `controlled_chaos/issues/threat-check-advisories-controlled-chaos.md`.
- Crisis, society, profession and civilian rules: the four `rules-*`
  issues in this project.

## Not checked

- The live site itself, its real response headers, CSP and 404 behavior,
  and the deployed commit: the sandbox network blocks the host. A later
  run with the host allowed should repeat the walk against production.
- Telemetry events reaching the Worker (host blocked).
- A real GPU and real phones; all runs used software WebGL, so timing
  numbers are only rough.
- A six-to-eight-card hand on a phone in landscape, and axe (the page is
  a single canvas, so axe sees almost nothing; finding 9 covers its name).
- The macOS and Android downloads.
