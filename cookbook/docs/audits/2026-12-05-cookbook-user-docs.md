# Cookbook user-docs audit, 2026-12-05

- Actor: cookbook
- Audit: user-docs
- Target: cookbook

Charter: make the cookbook a site Jim and his wife enjoy curating and
readers enjoy using, on its way to a book and a promotion. Rules read:
[product-lifecycle.md](../../../standards/docs/product-lifecycle.md),
[web.md](../../../standards/docs/web.md), [evals.md](../../../standards/docs/evals.md)
and "User docs" in [documentation.md](../../../standards/docs/documentation.md#user-docs).

## Since last look

This actor's first user-docs look. Earlier today its
[live-ux walk](2026-12-05-cookbook-live-ux.md) (in the same harvest)
covered what readers see; this audit checks what the guides tell them,
and, at the coordinator's ask, the management app's new guide in the open
[PR #1145](https://github.com/jimhillr/monorepo/pull/1145) at `cf8fa42`.
The reader guide is in good shape: almost every claim matches the code.

## Scope

- The reader guide, [docs/user/README.md](../user/README.md), claim by
  claim against `web/src/` (home, header, sidebar, recipe, plan,
  not-found), `core/src/calendar.rs`, `web/assets/styling/plan.css`, the
  `design_system/dioxus` appearance picker, and `content/week-*.md`.
- Its three screenshots.
- The management app guide, `cookbook/manage/docs/user/README.md` in
  PR #1145, against that PR's `manage/src/views.rs`, `access.rs`,
  `library.rs` and `main.rs` (read-only fetch of the PR head).

What matched: both home buttons and where they go, the ☰ sidebar and the
links moving into it below 768 px, Daily Recipes and Weekly Plans (this
week and the next three), Previous and Next day wrapping between 365 and
1, "Invalid Day" (1 to 365) and "Invalid Week", the plan's section order,
the ☐ boxes being CSS only, the three Appearance controls and their
options, and the privacy note's words. In the management guide: the
status table, the progress line, the status filters, the Weeks tab's
Complete, In progress and "missing" states, and the not-a-curator page.

## Findings

1. **The screenshots are stale.** The desktop home shot shows a **Login**
   button; the site and the guide say **Sign in with jimhillr**.
   [user-guide-screenshots-current](../../issues/user-guide-screenshots-current.md)
2. **"One recipe for every day" isn't true around the new year.** In 2026
   week 53 repeats days 362 to 364 from week 52, and days 1 to 3 come back
   in week 1 of 2027.
   [year-end-weeks-repeat-recipes](../../issues/year-end-weeks-repeat-recipes.md)
3. **The management app has no Sign out** (PR #1145), and its guide
   doesn't say how to leave a shared computer signed out.
   [manage-sign-out](../../issues/manage-sign-out.md)
4. **The management guide's help only works for Jim.** It sends curators
   to the Claude project, which is Jim's alone, and the "Sign-in isn't set
   up yet" notice speaks in infra terms.
   [manage-guide-help-for-curators](../../issues/manage-guide-help-for-curators.md)

## Smaller notes

- Every week file's description still gives 2024 dates ("December 02,
  2024 to December 08, 2024"). The site doesn't show it, but the book
  will; fix it with the content work.
- The guide could say that a recipe's number is the day it holds in the
  plan, not always the day of the year (week 53 is the exception above).
- Findings 3 and 4 are about code that is still in PR #1145; work them
  after it lands, or fold them into it.

## Already tracked

- Placeholder week themes shown to readers and staples listed twice:
  `hide-placeholder-themes` and `one-staples-list-per-plan`, from today's
  live-ux walk.
- The account button falling off a phone header:
  `account-button-fits-phone-header`, same walk.
- No search, and the filler recipe content: the requirements-reality
  issues of [2026-11-29](2026-11-29-cookbook-requirements-reality.md).

## Not checked

- The live sites (`*.pages.dev`, `*.workers.dev` and Auth0 are blocked by
  the sandbox's network policy) and a real curator sign-in with MFA.
- The app was not built for this audit; today's live-ux walk built the
  reader site from the same `main`.
