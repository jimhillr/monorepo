# Blue Eel requirements against reality, 2026-11-29

- Actor: requirements
- Audit: requirements-reality
- Target: sparkhill

## Since last look

First run of the requirements actor, so there is nothing to compare with.
Today's verdicts (`verdicts.json` on `evals-results`, 15:58 UTC) put
sparkhill at 3 of 10 requirements met and 0 of 6 musts. The Blue Eel app
isn't the reason: it passed every check it actually got. Two pieces of the
eval set-up are.

## Scope

The ten SPRK requirements in [requirements.md](../requirements.md) and the
50 evals in [evals.toml](../../evals.toml), against:

- the code: every cargo `filter` matched to its test in `webapp/src` and
  `webapp_cloudflare/tests` (all 27 match), every Playwright test in
  `webapp/e2e` and its tags, `index.html`, `_headers` and the two deploy
  projects' `mise.toml`;
- production: the 1,779 sparkhill results in
  `results/sparkhill/2026-11.jsonl` and the verdicts, both on the
  `evals-results` branch. The sandbox can't reach `*.pages.dev` (the
  proxy answers 403), so the live site was read only through those
  results. The last cd run (46271289181, 14:26 UTC, commit `b2fb7171`)
  passed every Blue Eel check;
- the engine: `standards/scripts/evals.sh` and `evals/cli/src/run.rs`,
  against [evals.md](../../../standards/docs/evals.md).

## Findings

1. **Blue Eel's live checks also run against the Perseus website** (fix,
   priority). The top-level project's `http` evals run in each deploy
   job with that job's `DEPLOY_URL`, and sparkhill has two deploys. On 16
   of 37 cd runs, all 9 http evals went to `jimhillr-sparkhill.pages.dev`
   and failed there ("body (1321 bytes) doesn't contain `<div
   id="main">`"; the website's CSP includes `cloudflareinsights.com`).
   Every verdict reason for SPRK-001 to SPRK-007 except the judge evals is
   "failed 3 of its last 7 cd runs". `--fail-on-must` fails the website
   deploy job too.
   [http-evals-bound-to-their-deploy.md](../../../evals/issues/http-evals-bound-to-their-deploy.md)
2. **SPRK-010 is `met`, but the menu doesn't close on Escape** (fix,
   priority). The accept says "Escape or a tap outside closes either".
   Only the settings panel handles `Key::Escape`, and only its Escape is
   tested. The live-ux audit saw the same on the deployed build.
   [blue-eel-menu-escape-eval.md](../../issues/blue-eel-menu-escape-eval.md)
3. **An open issue would break SPRK-006, and nothing would notice** (fix,
   priority). `issues/infra-blue-eel-web-analytics.md` asks for Cloudflare
   Web Analytics on Blue Eel. That would inject a third-party beacon into
   an app that promises "no third-party script" and is analytics-free.
   The CSP blocks the beacon, so neither the header eval nor the privacy
   smoke test would fail.
   [blue-eel-no-analytics-guard.md](../../issues/blue-eel-no-analytics-guard.md)
4. **Four route evals are one check, and it proves nothing about the
   route.** `app-loads-live`, `tracing-page-live`, `capital-level-live`
   and `home-page-live-for-progress` look for the shared shell's `<div
   id="main">`, which Pages serves for every path. `asset_contains` on
   text compiled into the wasm would catch a missing or stale bundle.
   [blue-eel-route-evals-check-content.md](../../issues/blue-eel-route-evals-check-content.md)
5. **Playwright evals of one requirement count the same tests, and some
   claim checks cd never runs.** They all use the default
   `@req:<ID>` grep: `go-through-every-level` and
   `go-through-every-technique` both reported "4 tests passed" in run
   46271289181. Three descriptions name tests that aren't `@smoke`.
   [blue-eel-playwright-evals-own-grep.md](../../issues/blue-eel-playwright-evals-own-grep.md)
6. **Accept clauses with no test**: a missed letter returning later, a
   missing or extra stroke failing, the first group b, c, d, f, every
   open letter needing 3 right first time, and `?practice=` links never
   saving progress.
   [blue-eel-course-rule-tests.md](../../issues/blue-eel-course-rule-tests.md)
7. **Shipped with no requirement**: the wrong-page screen (an `@smoke`
   test with no `@req`), the version in the menu, and stable letters
   coming back for review.
   [blue-eel-requirements-for-shipped-extras.md](../../issues/blue-eel-requirements-for-shipped-extras.md)
8. **The Perseus website is live with no requirements or evals.**
   [website-requirements.md](../../issues/website-requirements.md)

## Smaller notes

- SPRK-007 says the page has "the live app's description". `index.html`
  says "Learn to read", and no eval checks it. The live-ux audit called
  it wrong. Check it against blue.eel.education and add it to
  `install.spec.ts`.
- In a partial cd run, the engine skips Playwright evals with no
  matching tests instead of failing them. So if the smoke report goes
  missing, the only sign is the 3-day staleness rule. Worth an engine
  note once finding 1 is fixed.
- `home-page-live` checks the `apple-mobile-web-app-title` meta, not
  "Writing made simple!", which is only in the wasm. An `asset_contains`
  on that text would be a better SPRK-001 check.
- SPRK-003's `no_letter_passes_as_another` draws ideal letters. It covers
  some missing-stroke cases (l for t) only by accident.

## Already tracked

- The four judge evals (`first-session-judged`, `demonstrations-judged`,
  `tracing-judged`, `progress-judged`) have never run. They are the only
  judge evals in the repo, and they keep SPRK-001, 002, 003 and 005
  at-risk on their own: [eval-engine-phase-7-judge-requirements.md](../../../issues/eval-engine-phase-7-judge-requirements.md)
  (backlog). Blue Eel is top priority, so that issue is worth raising to
  `priority`. Until then, an agent on a host that can reach `*.pages.dev`
  could grade the four rubrics by hand and publish the results.
- Keyboard handling, contrast, page titles, fitting the screen and
  rotating the device: the Blue Eel live-ux audit's issues (in today's
  audit inbox).
- The 200 answer for unknown addresses (WEB-106): MR !40.

## Not checked

- The live site directly: the sandbox can't reach `*.pages.dev`, so
  production evidence is the cd results only.
- The judge rubrics themselves, which need a real browser against
  production, a real finger and an adult's eye for stroke order.
- Whether each recorded pattern matches blue.eel.education's current
  data (SPRK-002's "the live app's own recorded pattern").
