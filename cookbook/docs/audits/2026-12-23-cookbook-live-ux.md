- Actor: cookbook
- Audit: live-ux
- Target: cookbook

# Cookbook live-ux audit through the product lens, 2026-12-23

A reader's walk of cookbook.jimhillr.com two days before Christmas: today's
dinner, this week's plan and shopping, a shared recipe link, and the book.
This is the first walk of the live site; the
[2026-12-05 walk](2026-12-05-cookbook-live-ux.md) used a local build.

## Since last look

**Much better.** All 365 recipes and 53 plans are real, with themes and
safety facts, where the last walk met generated filler. All four findings
from 2026-12-05 are fixed on the live site, and their issue files are
deleted with this report:

- `account-button-fits-phone-header`:
  with sign-in blocked, the button ends at x 304 on a 320 px phone.
- `hide-placeholder-themes`: no
  plan file has a placeholder theme any more.
- `one-staples-list-per-plan`:
  one Kitchen Staples list, with amounts.
- `recipe-shows-its-day-and-week`:
  shown under the title (finding 3 is a fault in it).

The `web-*` issues from the web actor's 2026-11-29 walk that this walk
could see are still open and still true.

## Scope

- The live site at commit `fa731a2`, deployed 2026-12-23 18:55 UTC, with
  Playwright and axe-core 4.10.2 at 1280x800, Pixel 5 (393 px) and 320 px,
  light and dark, on `/`, `/recipe/357`, `/plan/52` and `/book`.
- The phone menu, next and back, out-of-range days, weeks and book pages,
  the 404 page, the book by keyboard and at a tablet size, print styles,
  the header with sign-in blocked, and the site with its clock set to 28
  and 30 December 2026.
- Every recipe file's times against its steps, and the code in `web/src`,
  `data_md/src` and `core/src/calendar.rs`, on `main` at `7381987`.
- Screenshots and `walk.json` are in the audit inbox folder, not in this
  patch.

## Findings

1. **Two slow dishes say they cook in minutes.** The pot roast says "Cook:
   3 min" (it takes 3 hours 30 minutes) and the beef and barley stew "Cook:
   2 min" (2 hours), on the site and in the book. Not
   filed: fixed the same day in [PR 2052](https://github.com/jimhillr/monorepo/pull/2052).
2. **On a phone, picking a page in the menu looks like nothing happened.**
   The menu stays open and the new page's title is 1,268 px down, off the
   screen. Issue:
   [phone-menu-closes-after-a-pick](../../issues/phone-menu-closes-after-a-pick.md).
3. **From Monday 28 December, today's recipe shows the wrong date.** It
   says Friday 25 December and links week 52's shopping list. Issue:
   not filed, fixed the same day in [PR 2045](https://github.com/jimhillr/monorepo/pull/2045).
4. **The book's arrow keys don't work** on opening or after pressing
   **Next ›**, though the guide says they turn pages. Issue:
   [book-arrow-keys-work-at-once](../../issues/book-arrow-keys-work-at-once.md).
5. **Six dinners need starting hours or a night ahead, and neither their
   times nor the plan says so.** Issue:
   [recipe-says-when-to-start](../../issues/recipe-says-when-to-start.md).
6. **Today's dinner is hard to find from the home page.** It isn't named,
   and its button is 1,401 px down on a phone. Issue:
   [home-shows-todays-dinner](../../issues/home-shows-todays-dinner.md).
7. **A plan's seven dinners come last**, 4,547 px down on a phone. Issue:
   [plan-lists-dinners-first](../../issues/plan-lists-dinners-first.md).
8. **The recipe page leaves out equipment and the source credit** that the
   book prints. Issue:
   [recipe-shows-equipment-and-source](../../issues/recipe-shows-equipment-and-source.md).
9. **The book is unreadable on a phone**: 7.7 px steps and index links 9 px
   high. Issue: [book-readable-on-a-phone](../../issues/book-readable-on-a-phone.md).

## Smaller notes

- Layout shift on a first visit is 1.5 to 2.2 on the home, recipe and plan
  pages at 393 px (two runs each, no throttling), and near 0 once the files
  are cached. [web-recipe-layout-shift-on-phones](../../issues/web-recipe-layout-shift-on-phones.md)
  says the home page measures 0 and names only the recipe page; the fix
  should cover all three.
- The user guide still says "Many days still hold a stand-in"; none do.
- The shopping list puts "refrigerated cheese tortellini" under Pantry.
- `/book/0` and `/book/9999` show the first and last page but keep the
  wrong address.
- A printed recipe keeps the Previous day and Next day buttons.
- The menu button and **Sign in** are 32 px high; the design system's
  target is 44 px.
- Good: no console errors, failed requests or sideways scrolling at any
  size, back returns to the same place, next starts at the top, and axe
  finds no WCAG A or AA violations in light or dark.

## Already tracked

- Water and leftovers on the shopping list: filed by this actor's
  requirements-reality run today, waiting in the same harvest.
- Repeated recipes around the new year:
  [year-end-weeks-repeat-recipes](../../issues/year-end-weeks-repeat-recipes.md).
- `CookbookCookbook` as every title:
  [web-duplicate-page-title](../../issues/web-duplicate-page-title.md).
- Landmarks and two top headings:
  [web-one-h1-and-main-landmark](../../issues/web-one-h1-and-main-landmark.md).
- Every path answers 200 with the app shell:
  [web-shell-answers-every-path](../../issues/web-shell-answers-every-path.md).
- The 404 page's debug text:
  [not-found-debug-dump](../../issues/not-found-debug-dump.md).
- Emoji icons, including a calendar that says July 17:
  [icons-jimhillr-set](../../issues/icons-jimhillr-set.md).
- Recording before consent: [posthog-behind-consent](../../issues/posthog-behind-consent.md).
- Sign-in that never finishes, and the curators' library page: PR
  [#2023](https://github.com/jimhillr/monorepo/pull/2023), open.

## Not checked

- A real sign-in and anything behind it (PR #2023 isn't live, and there is
  no reader or curator account here).
- Real phones and Safari; the phone sizes are emulated in Chromium.
- Lighthouse timings (the performance actor ran them on 2026-12-19).
- All 373 book pages by eye; CI checks them for overflow.
