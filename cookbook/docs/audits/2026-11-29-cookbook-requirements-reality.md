- Actor: cookbook
- Audit: requirements-reality
- Target: cookbook

# Cookbook requirements against reality, 2026-11-29

Each requirement in [requirements.md](../requirements.md) and each eval in
[evals.toml](../../evals.toml) checked against the code, the content and the
latest eval results (`evals-results` branch, generated 2026-11-29 14:10 UTC).

## Since last look

First run of the cookbook actor; there is no earlier report to compare.
The verdicts today: 4 of 9 requirements met (all 3 musts), COOK-003,
COOK-004 and COOK-007 `unknown` for want of production results, COOK-008
and COOK-009 `unknown` with no evals (both unbuilt and tracked).

## Scope

- `docs/requirements.md`, `docs/mission.md`, `docs/roadmap.md`,
  `docs/threat.toml` and `evals.toml`.
- Every Playwright spec in `web/tests/` and its `@req:` and `@smoke` tags,
  the cargo eval filters, and the components in `web/src/components/` and
  `core/src/calendar.rs` they exercise.
- All 365 recipe files and 53 plan files in `content/`, read for COOK-007's
  rubric (titles, tags, first steps).
- `results/cookbook/2026-11.jsonl` and `verdicts.json`.

## Findings

1. **COOK-007 is not met, but reads as `unknown`.** Its only eval is a
   `judge` that has never run (no judge result this month; the grader is
   [eval engine phase 7](../../../issues/eval-engine-phase-7-judge-requirements.md),
   backlog). Graded by hand from the files, the rubric fails: 120 of 365
   recipes share a title with another, 41 titles repeat, "Crispy zucchini
   Bites" appears 15 times, titles contradict their text ("Crispy zucchini
   Bites" is "a delicious thai dish combining chicken with fresh zucchini
   served with noodles", tagged `snack`), and 57 recipes open with
   "Prepare fish by cutting into bite-sized pieces". The roadmap already
   calls the recipes placeholders; the verdicts don't.
   Issue: [cook-007-unmet-in-content](../../issues/cook-007-unmet-in-content.md).
2. **The mission has no requirement.** Nothing measures progress toward
   the book (recipes cooked, tested, book-ready), so the coverage badge can
   be green while the product's purpose stands still.
   Issue: [requirement-book-progress](../../issues/requirement-book-progress.md).
3. **COOK-003 and COOK-004 are `unknown` only for want of a `cd` stage.**
   Their Playwright tests are read-only and could run in the smoke set.
   Issue: [cd-evals-cook-003-004](../../issues/cd-evals-cook-003-004.md).
4. **`plan-page-live` checks text the page never shows.** It looks for
   "Week 1 Plan" in the bundle; the page renders "Meal Plan for Week 1",
   and "Week 1 Plan" is the raw title of `content/week-1.md`, embedded in
   the wasm. It would pass with a broken plan page. `recipe-page-live` has
   the same shape. Issue:
   [live-http-evals-check-rendered-text](../../issues/live-http-evals-check-rendered-text.md).
5. **COOK-006's "this week" is untested.** The code links the home card,
   header and sidebar to the current ISO week (`Route::Plan { week:
   current_week }`), but the home test accepts any plan link and the
   sidebar tests are untagged and only count links.
   Issue: [cook-006-this-week-tests](../../issues/cook-006-this-week-tests.md).
6. **Shipped promises with no requirement.** The privacy note, PostHog
   staying off non-production hosts, the appearance picker, the strict CSP
   and "anyone can cook from it with no account" are all built and mostly
   tested, but no requirement holds them, so no verdict would show a break.
   Issue: [requirements-for-shipped-promises](../../issues/requirements-for-shipped-promises.md).
7. **Requirement text has drifted.** Drafted from the retired `ISSUES.md`;
   COOK-001's leap-year rule is now only a fallback (31 Dec 2028 gets week
   52's Sunday, day 364); COOK-005 says every page but scans four; COOK-009
   names Jim alone, the mission two curators.
   Issue: [requirements-text-refresh](../../issues/requirements-text-refresh.md).

## Smaller notes

- Every recipe page shows its internal `day-N` tag to readers (the day is
  stored as a tag in each file and `recipe.rs` renders all tags). It goes
  away with [drop-deprecated-day-ids](../../issues/drop-deprecated-day-ids.md)
  if that issue drops the tag too; worth saying there.
- 52 of 53 plan files still describe their week with 2024 dates ("January
  01, 2024 to January 07, 2024"). The site doesn't show the line, but the
  manuscript export and the management app will read it.
- 53 plans hold 371 slots for 365 recipes: week 53 reuses days 362 to 365
  and 1 to 3, so in a year with no week 53 (2027) recipe 365 is never
  today's recipe. Fine for COOK-001 as written; a curator choice for the
  book.
- The four axe tests are titled "no critical accessibility violations" but
  fail on any WCAG 2 A or AA violation, which is stricter and correct; the
  titles undersell them.
- `threat.toml`'s summary says "no stored user data" while session replay
  sends recordings to PostHog (its threat COOK-T4 covers the recording itself); left for
  the `risk` audit.

## Already tracked

- COOK-008 (themes and staples):
  [plan-themes-and-staples](../../issues/plan-themes-and-staples.md).
- COOK-009 (rearranging plans):
  [manage-plan-editor](../../issues/manage-plan-editor.md).
- Management app requirements ("only curators can sign in", "log a cook",
  "edit without git"): the roadmap's technical "Evals" item and
  the app shell (`manage-app-shell`, since done: COOK-011 and COOK-012), which ships its
  requirements and evals.
- Sign-in on the public site, against the mission (and
  `auth-navbar.spec.ts`, which asserts a Login button on every page):
  [remove-public-sign-in](../../issues/remove-public-sign-in.md).
- The judge stage itself:
  [eval-engine-phase-7-judge-requirements](../../../issues/eval-engine-phase-7-judge-requirements.md).

## Not checked

- **The live site.** This sandbox's network policy blocks
  `jimhillr-cookbook.pages.dev`, so production was judged from the latest
  `cd` results instead (run 46267946998: recipe, plan, axe and header
  smoke tests and both `http` evals passed).
- The Playwright suite was not run locally; results come from CI runs
  46214638537 and 46267946998.
- The management app (`cookbook/manage`) isn't on `main` yet.
