# Blue Eel actor: requirements-reality of blueeel, 2026-11-29

- Actor: blueeel
- Audit: requirements-reality
- Target: blueeel

## Since last look

First look at the `blueeel` folder by this actor. Its earlier run today
was `live-ux` of `sparkhill` (Blue Eel's live app,
`sparkhill/docs/audits/2026-11-29-blueeel-live-ux.md`). The actor's first
audit, `live-ux`, doesn't apply here: `blueeel` isn't deployed anywhere
(`docs/cost.toml`, `docs/threat.toml`), so this run took the next one.

## Scope

Everything in `blueeel/` at `main` `a363c79`: `src/main.rs`,
`tests/integration_tests.rs`, `README.md`, `CONTRIBUTING.md`,
`docs/user/README.md`, `docs/cost.toml`, `docs/threat.toml`,
`Cargo.toml`, `mise.toml`, `royalty.toml`; every other file in the repo
that names `blueeel`; and the published eval results
(`evals-results/verdicts.json` and `badges/blueeel.svg`, generated
2026-11-29T17:32Z).

`cargo test` passes (8 of 8). With no deploy and no `dx` in the sandbox,
the run rendered the `App` component with `dioxus-ssr` 0.6 in a scratch
crate and walked the HTML with Playwright on an iPhone 13, a 320 px
phone and a 1280x800 desktop, with axe-core 4.10. Screenshots and
`walk.json` are in the inbox folder
`2026-11-29-blueeel-requirements-reality-blueeel/screens/`, not in the
repo.

## Findings

1. **There is no requirement for anything, and it's not clear there
   should be.** `blueeel` has no `docs/requirements.md` and no
   `evals.toml`; its badge reads "0%, no requirements". It is a product in
   decision 0019 and `chores/src/tiers.rs`, yet Blue Eel the product is
   `sparkhill/blue_eel`, which even stores its settings under `blueeel.*`
   localStorage keys. The stub has no deploy, no users and no feature
   beyond one welcome page, and the root issue that would deploy it
   (`issues/pages-deploys-smoke-playwright-tests-blueeel.md`) would
   publish promises it doesn't keep. Jim should say whether it is
   retired, kept as the future lessons app, or renamed.
   Issues: `blueeel/issues/decide-blueeel-future.md`, then
   `blueeel/issues/draft-blueeel-requirements.md`.
2. **The tests check source text, not the app.** All 8 tests read files
   as strings (`main.rs` contains `fn App()` and "blue eel", the README
   mentions Dioxus, `.gitignore` has `/target`). Removing a section of the
   page or breaking the nav leaves them green. Rendering with
   `dioxus-ssr` works and is the cheap fix.
   Issue: `blueeel/issues/render-tests-not-source-greps.md`.
3. **The page and README claim features that don't exist.** The README
   says the app "offers" lessons, training, strategies and activities;
   the page says "Our platform offers interactive lessons, personalized
   learning paths". There is one static page, and the lesson cards do
   nothing (the user guide is honest about this). The footer's
   "© 2024 Blue Eel Education. All Rights Reserved." is backed by nothing
   else in the repo. `CONTRIBUTING.md` says Dioxus CLI 0.7.2; `mise.toml`
   pins 0.6. Issue: `blueeel/issues/honest-page-and-readme.md`.
4. **Small phones break the layout.** At 320 px the Lessons pill is cut
   off and the lesson cards overrun their section (a 250 px grid minimum
   inside 40 px padding); headings are 40 to 48 px on a 390 px phone; axe
   finds no `main` landmark and three sections outside landmarks.
   Issue: `blueeel/issues/small-screen-layout.md`.

## Smaller notes

- axe's `html-has-lang` hit comes from the audit's own HTML wrapper; the
  real page uses `dx`'s default `index.html`, which wasn't checked.
- Footer links use `target="_blank"` without `rel`; modern browsers
  imply `noopener`, so this is style only.
- The CHADD link is written `https://CHADD.org` (works, but the user guide
  says `chadd.org`).
- No `docs/project.toml`, so the actors can't read its plane and kind
  (also noted by the docs actor's `docs-truth` run of sparkhill today).
  `standards/docs/product-lifecycle.md` cites decision 0022 for that file,
  but `standards/docs/decisions/0022-*` isn't on `main`.
- No `docs/mission.md` or `docs/roadmap.md` (promotion gate G1). Not worth
  an issue until finding 1 is decided.
- The user guide tells people their reports become issues "in
  `blueeel/issues/`", a folder that this patch creates for the first
  time.
- `Cargo.lock` is git-ignored for this binary crate; `mise.toml` relies
  on that to float dioxus-cli 0.6.x with dioxus.

## Already tracked

- Deploy and `@smoke` tests: `issues/pages-deploys-smoke-playwright-tests-blueeel.md`
  (finding 1 suggests holding it).
- Inline styles instead of the design system's CSS:
  `issues/design-system-phase-5-link-dist.md`.
- Feedback button staff modes: `issues/user-feedback-phase-8-staff-modes-everywhere.md`.

## Not checked

- The page as `dx` builds it for the web (wasm), its `index.html`, and
  any production behaviour: there is no deploy.
- Web standard rules for search and agents (WEB-1xx, WEB-2xx) and
  performance budgets, which start applying at the first deploy.
