# 0001. Holidays are dated recipes laid over a holiday-free year, with their own part in the book

- Status: Proposed (waiting on Jim's approval)
- Date: 2026-12-12
- Asked for by: Jim, 2026-12-12: "Since holidays might fall in different
  weeks each year, we should have some way to 'override' a recipe for a
  week with holiday recipes. This would be especially challenging in the
  book form, so let's think deeply about it and create a design."
- Design: [holiday overrides plan](../plans/2026-12-holiday-overrides.md)

## Context

The 53 weekly plans are tied to an ISO week number and no year, and the
holiday recipes were written into the weeks where the holidays fall in
2026. Holidays move: Thanksgiving is in week 47 or 48, Easter in weeks 12
to 17, Lunar New Year in weeks 4 to 8, and even a fixed date such as
Christmas Eve falls on a different weekday, and sometimes a different ISO
week, each year. In 2027 the plans would put Thanksgiving and Christmas
Eve a week late and never show the New Year's Eve steak, which lives in
week 53, a week 2027 doesn't have. The printed book has no year at all, so
it can't say which week a holiday is in.

## Options

Each option costs $0 a month at every scale (static content in the
Cookbook web app on Cloudflare Pages, no vendor, no database); they differ
in Claude Code effort and in how they read.

1. **Dated overlay, day's recipe set aside, Holidays part in the book
   (chosen).** Holidays are files with a date rule computed in Rust; their
   recipes replace the plan's recipe on those dates, the displaced recipe
   is listed as set aside for the year and left off the shopping list, and
   the book prints holidays in their own part with year-free week ranges.
   About 6 PRs once, including about 11 new ordinary recipes to refill the
   weeks.
2. **Swap with a home slot.** Holiday recipes stay in the plans at a usual
   day and trade places with the recipe on the real date. Every recipe is
   cooked once a year, but two weeks change for each moved holiday, and
   the printed week pages are wrong whenever the holiday moves. About 4
   PRs (no refill), but the book can't be made right.
3. **Leave holidays in the plans and fix them by hand each year.** No code,
   but about 1 content PR a year forever, the book is right for one year
   only, and week 53 holidays still vanish in 52-week years.

## Decision

Option 1, as the [plan](../plans/2026-12-holiday-overrides.md) lays out:

1. A holiday is `content/holidays/<slug>.md` with a `Date:` rule (fixed
   date, nth or last weekday of a month, relative to Easter, or a table of
   dates for lunisolar holidays), a priority, an optional "shop ahead"
   note, and up to seven recipes, each on a day relative to the holiday.
   `cookbook_core::holidays` computes the dates.
2. On each date a holiday covers, its recipe replaces the plan's recipe,
   which is set aside for the year: listed with a link, not shopped for.
   When two holidays share a date, the lower priority number wins.
3. Weekly plans and their themes are holiday-free. Today's recipe, the
   sidebar, the plan page and the shopping list all read one resolved week
   for the real ISO year, so Saturday's list for next week includes the
   week's holiday recipes.
4. Week 53 is an encore week of repeats and never a holiday's home.
5. The book adds a how-to page, contents, a week 53 page and a Holidays
   part: an opening page per holiday with its rule in words, the weeks it
   can fall in, ten years of dates from the edition year, and its recipe
   pages. The index lists holiday recipes and holiday names by page, so it
   needs no week or year.

## Consequences

- New requirement COOK-015, "Holidays land on their real date every year",
  with e2e tests on fixed clocks.
- The holiday recipes leave the week files, and about 11 new ordinary
  recipes take their slots; holiday week themes are reworded.
- The book grows by about 24 pages.

## Cost at scale

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 39 | $0 | Cloudflare Pages, 500 builds a month: unchanged | About 6 PRs once, then nothing a month |
| 5x | 195 | $0 | Same; only Cookbook uses it | Same; about 1 more PR if another product wants holiday dates in a shared library |
| 100x | 3,900 | $0 | Same | Same |

## Downsides

- A recipe the holiday displaces is skipped that year.
- The Lunar New Year dates table must be extended by hand before it runs
  out; an eval warns three years ahead.
- The holiday set is Jim's household's; changing it is a content change.

## Follow-up

The five phases are issue files in [`../../issues/`](../../issues/) under
the epic "Holidays".
