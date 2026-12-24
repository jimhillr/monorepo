- Actor: cookbook
- Audit: requirements-reality
- Target: cookbook

# Cookbook requirements against reality, 2026-12-23

Each requirement in [requirements.md](../requirements.md) and each eval in
[evals.toml](../../evals.toml) checked against the code, the content, the
latest eval results (`evals-results` branch, generated 2026-12-23 03:54
UTC, production at `080ad43`) and the live site at cookbook.jimhillr.com.

## Since last look

Better. The [2026-11-29 report](2026-11-29-cookbook-requirements-reality.md)
found 365 generated placeholders; today all 365 recipes are real `draft`
dishes with sources, there are no duplicate titles (the ratchet baseline is
0), and the requirements grew from 9 to 14 (status, management app access
and progress, the book, recipe safety). The verdicts: 5 of 14 met, 4 of
5 musts. COOK-016, a must, is `unknown` for want of a production eval.

Of the seven issues from last time, one was worked (COOK-007's content,
whose issue is gone) and one is effectively done
([requirement-book-progress](../../issues/requirement-book-progress.md):
COOK-010 and COOK-012 now measure progress toward the book; it can be
deleted). The other five are still open and still true:
[cd-evals-cook-003-004](../../issues/cd-evals-cook-003-004.md),
[live-http-evals-check-rendered-text](../../issues/live-http-evals-check-rendered-text.md)
(`plan-page-live` still looks for "Week 1 Plan", the raw title of
`content/week-1.md`, while the page says "Meal Plan for Week 1"),
[cook-006-this-week-tests](../../issues/cook-006-this-week-tests.md),
[requirements-for-shipped-promises](../../issues/requirements-for-shipped-promises.md)
and [requirements-text-refresh](../../issues/requirements-text-refresh.md).

Progress toward the book itself has not moved: 0 of 365 recipes are
`tested` or `book-ready`.

## Scope

- `docs/requirements.md`, `docs/mission.md`, `evals.toml`, `README.md`,
  and every issue file in `issues/`.
- Every cargo eval filter against the test names in the project, and every
  Playwright spec in `web/tests/` for its `@req:` and `@smoke` tags.
- `cargo run --manifest-path evals/Cargo.toml -- check`.
- `results/cookbook/2026-12.jsonl` (2,335 results) and `verdicts.json`.
- All 365 recipe files and 53 plan files in `content/` (status, tags,
  ingredients).
- The live site with Playwright at 375 px and 1280 px: home, recipes 1, 358
  and 400, plans 1, 52 and 60, and `/book`; no console errors on any.

## Findings

1. **Two evals match no test, and the verdicts count them anyway.**
   `evals check` warns (EVL-003) that `recipe-day-links` looks for
   `test_adjacent_recipe_days` (the test is
   `adjacent_recipe_days_wrap_round_the_year`) and `manage-token-rules`
   looks for `each_broken_rule_is_refused` (now in `auth_sdk`). The first
   has never produced a result; the second's last result is 2026-12-08,
   and COOK-011 is still `met` on it. EVL-003 is a warning, so CI stays
   green. Issue:
   [eval-filters-match-real-tests](../../issues/eval-filters-match-real-tests.md).
2. **COOK-016, a must, has no production eval.** `evals check` warns
   EVL-004 and the verdict is `unknown`. The live site does show the
   safety lines (recipe 358: "Contains: milk, wheat", the guide note and
   "Not yet kitchen-tested"), so the gap is the eval, not the site.
   COOK-010 and COOK-014 have the same gap. Issue:
   [cd-evals-cook-016-safety](../../issues/cd-evals-cook-016-safety.md).
3. **COOK-007 promises meals the content doesn't have.** It and the
   README promise breakfast, lunch, dinner and dessert; all 365 recipes are
   tagged `dinner`. Its only content eval, a judge, has never run, so it
   would stay `unknown` even if the text were right. Issue:
   [cook-007-says-dinners](../../issues/cook-007-says-dinners.md).
4. **The shopping list asks you to buy water and leftovers.** Week 52
   lists "10 1/2 cups water", "1 leftover ham bone" and "2 cups cooked
   ham" beside the spiral ham they come from. 34 ingredient lines are
   plain water. COOK-003's evals check summing and aisles, not whether an
   item needs buying. Issue:
   [shopping-list-leaves-out-water-and-leftovers](../../issues/shopping-list-leaves-out-water-and-leftovers.md).
5. **The requirements and mission predate the one-app decision.** Jim
   folded the management app into Cookbook on 2026-12-19, but the mission,
   COOK-011, COOK-012, the `manage-api-live-refuses-strangers` eval's host
   and [remove-public-sign-in](../../issues/remove-public-sign-in.md)
   still assume a separate app and a public site without sign-in. Issue:
   [requirements-follow-one-app](../../issues/requirements-follow-one-app.md).

## Smaller notes

- Plan files still carry 2024 dates ("Year: 2024", "December 23, 2024 to
  December 29, 2024" in `content/week-52.md`), as noted last time. The
  site doesn't show them, but the book export and the curator pages read
  them.
- On a phone, a plan's seven recipes ("Recipes This Week") come after a
  shopping list of about 70 items, so the plan itself is a long scroll
  away. COOK-002 doesn't say where they go; worth a look in the next
  `live-ux` run.
- Week 52 is Christmas week this year by luck: in 2027 its ham lands on
  29 December. Tracked by the holiday issues
  ([holidays-resolved-weeks](../../issues/holidays-resolved-weeks.md)).
- Staples sum per unit without converting ("4 teaspoons + 1 tablespoon
  kosher salt"). That meets COOK-003 as written.
- The page title is "CookbookCookbook" (tracked:
  [web-duplicate-page-title](../../issues/web-duplicate-page-title.md)).
- Untagged specs with no requirement: `auth-navbar`, `auth-redirect`,
  `csp`, `home-intro`, `privacy-note`, `sidebar`, `sidebar-toggle`,
  `sidebar-header-gap`. Covered by
  [requirements-for-shipped-promises](../../issues/requirements-for-shipped-promises.md)
  and [cook-006-this-week-tests](../../issues/cook-006-this-week-tests.md).

## Already tracked

- COOK-003 and COOK-004 in production:
  [cd-evals-cook-003-004](../../issues/cd-evals-cook-003-004.md).
- `http` evals checking bundle text, not the page:
  [live-http-evals-check-rendered-text](../../issues/live-http-evals-check-rendered-text.md).
- COOK-006's "this week":
  [cook-006-this-week-tests](../../issues/cook-006-this-week-tests.md).
- Requirement text drift (COOK-001 leap year, COOK-005 "every page",
  COOK-009 "Jim"):
  [requirements-text-refresh](../../issues/requirements-text-refresh.md).
- COOK-009: [manage-plan-editor](../../issues/manage-plan-editor.md).
- COOK-015, holidays:
  [holidays-resolved-weeks](../../issues/holidays-resolved-weeks.md).
- Kitchen-tested progress:
  [kitchen-tested-mark](../../issues/kitchen-tested-mark.md).
- Session replay before consent:
  [posthog-behind-consent](../../issues/posthog-behind-consent.md).

## Not checked

- The management app's pages behind sign-in (no curator account here).
  Its `/api/me` answered 401 on cookbook-manage.jimhillr.com; the
  `workers.dev` host is blocked by this sandbox's network policy.
- The Playwright and cargo suites were not run locally; results come from
  CI run 51193025014 and its deploy.
- Recipes were read for tags, status and ingredients, not judged one by
  one for whether they cook as written (the COOK-007 judge's job).
