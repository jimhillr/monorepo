# Plan: holiday recipes that land on the right day every year

Status: proposed, 2026-12-12. Waiting on Jim's approval of
[decision 0001](../decisions/0001-holidays-are-dated-overrides.md).

## Goal

Jim, 2026-12-12: "Since holidays might fall in different weeks each year,
we should have some way to 'override' a recipe for a week with holiday
recipes. This would be especially challenging in the book form, so let's
think deeply about it and create a design."

Today the cookbook is 53 weekly plans tied to an ISO week number and no
year ([content format](../content-format.md#plan-files)), and the holiday
recipes were written into the weeks where the holidays fall in 2026:
turkey on the Thursday of week 48, cioppino on the Thursday of week 52, ham
on its Friday, steak on the Thursday of week 53, Lunar New Year in week 5,
Valentine's in week 7, St. Patrick's in week 11, Easter lamb on the Sunday
of week 14 and Memorial Day in week 22. That is only right for one year,
and for some holidays not even that:

| Holiday | Plans put it on | 2026 | 2027 | 2028 | 2029 | 2030 |
| --- | --- | --- | --- | --- | --- | --- |
| Lunar New Year | week 5 | Tue, wk 8 | Sat, wk 5 | Wed, wk 4 | Tue, wk 7 | Sun, wk 5 |
| Valentine's Day | Sat, wk 7 | Sat, wk 7 | Sun, wk 6 | Mon, wk 7 | Wed, wk 7 | Thu, wk 7 |
| Mardi Gras | (none) | Tue, wk 8 | Tue, wk 6 | Tue, wk 9 | Tue, wk 7 | Tue, wk 10 |
| St. Patrick's Day | Sun, wk 11 | Tue, wk 12 | Wed, wk 11 | Fri, wk 11 | Sat, wk 11 | Sun, wk 11 |
| Easter | Sun, wk 14 | Sun, wk 14 | Sun, wk 12 | Sun, wk 15 | Sun, wk 13 | Sun, wk 16 |
| Memorial Day | Mon, wk 22 | Mon, wk 22 | Mon, wk 22 | Mon, wk 22 | Mon, wk 22 | Mon, wk 22 |
| Thanksgiving | Thu, wk 48 | Thu, wk 48 | Thu, wk 47 | Thu, wk 47 | Thu, wk 47 | Thu, wk 48 |
| Christmas Eve | Thu, wk 52 | Thu, wk 52 | Fri, wk 51 | Sun, wk 51 | Mon, wk 52 | Tue, wk 52 |
| New Year's Eve | Thu, wk 53 | Thu, wk 53 | Fri, wk 52 | Sun, wk 52 | Mon, wk 1 | Tue, wk 1 |

So in 2027 Thanksgiving turkey would be planned a week late, Christmas Eve
a week late, and the New Year's Eve steak never at all, because 2027 has no
week 53. Even "fixed" holidays move: a fixed date falls on a different
weekday, and so sometimes a different ISO week, every year. The 2026 Lunar
New Year and St. Patrick's Day are already in the wrong week.

## Design

The one idea: **the weekly plans are an ordinary, holiday-free year, and
holidays are a separate layer of recipes pinned to dates, which Rust works
out for the real year and lays over the plan.** Everything else follows from
that.

### 1. How holidays are defined

One file per holiday, `content/holidays/<slug>.md`, in the same hand-written
Markdown as recipes and plans (files before databases, one file per item):

```markdown
# Thanksgiving

Date: fourth Thursday of November
Priority: 20
Shop ahead: A frozen turkey breast needs about three days in the fridge, so buy it the Saturday before.

A small-table Thanksgiving: a roast on the day, then two nights of
leftovers.

## Recipes

- On the day: 09bfacf6-685b-4092-8c7e-389d53ab6a74
- 1 day after: a7af5154-31e3-47d5-8470-86efe5831b39
- 2 days after: <Turkey Tetrazzini's UUID>
```

| Field | Required | Meaning |
| --- | --- | --- |
| `# Name` | yes | The holiday's name, shown on the plan page and in the book. |
| `Date:` | yes | When it falls, in words (the rules below). |
| `Priority:` | yes | Which holiday wins when two put a recipe on the same date (lower wins; no two holidays share a number). |
| `Shop ahead:` | no | A note shown on the shopping list of the week before. |
| intro paragraph | yes | One or two sentences for the plan page and the book's holiday page. |
| `## Recipes` | yes | Each recipe with its day relative to the holiday: `N days before`, `On the day`, `N days after`. At most seven, so at most one week's worth. |

`Date:` takes a small closed grammar that `cookbook_core::holidays` parses
into a Rust enum and computes for any year with `chrono`, which the core
already uses (no new crate):

| Kind | Written as | Examples |
| --- | --- | --- |
| Fixed date | `<Month> <day>` | Valentine's Day (`February 14`), St. Patrick's Day, Christmas (`December 25`), New Year's Day (`January 1`) |
| Nth weekday of a month | `<first..fourth> <Weekday> of <Month>` | Thanksgiving, Mother's Day (`second Sunday of May`) |
| Last weekday of a month | `last <Weekday> of <Month>` | Memorial Day (`last Monday of May`) |
| Relative to Western Easter | `Easter`, `N days before Easter`, `N days after Easter` | Easter, Mardi Gras (`47 days before Easter`) |
| A table of dates | `see dates`, then a `## Dates` list of ISO dates | Lunar New Year (lunisolar: no short formula) |

Easter is the anonymous Gregorian algorithm, about fifteen lines of integer
arithmetic, tested against published dates. Lunar New Year (and later any
lunisolar holiday such as Passover or Diwali) is a table copied from an
authoritative almanac, the Hong Kong Observatory's for Lunar New Year, with
the source named in the file. A year missing from the table means the
holiday isn't placed that year, never a wrong guess, and a dated eval warns
three years before a table runs out. Orthodox Easter would be one more rule
when someone wants it.

The first holidays are the ones the week PRs already wrote recipes for.
Christmas Eve belongs to Christmas, and New Year's Eve to New Year's Day,
so each pair is one holiday whose recipes run across two or three days:

| Holiday | Date rule | Recipes (taken out of the weeks) |
| --- | --- | --- |
| New Year | `January 1` | 1 day before: Pan-Seared Steak with Garlic Butter; on the day: New Year's Day Celebration Pancakes |
| Lunar New Year | `see dates` | 1 day before (the reunion dinner): Pork and Cabbage Potstickers |
| Valentine's Day | `February 14` | Steak au Poivre |
| St. Patrick's Day | `March 17` | Corned Beef and Cabbage |
| Easter | `Easter` | Navarin (Spring Lamb Stew) |
| Memorial Day | `last Monday of May` | One grilling recipe from week 22, the curators' pick |
| Thanksgiving | `fourth Thursday of November` | Herb-Roasted Turkey Breast, then Turkey and Wild Rice Soup, then Turkey Tetrazzini |
| Christmas | `December 25` | 1 day before: Cioppino; on the day: Brown Sugar Glazed Holiday Ham; 1 day after: Ham and White Bean Soup |

Mardi Gras and Halloween get a file once a curator writes a recipe for
them; a holiday with no recipes isn't shown.

### 2. What an override displaces, and where that recipe goes

On each holiday date the holiday's recipe **replaces the plan's recipe for
that day, and the displaced recipe is set aside for the year**: the plan
page still lists it under "Set aside this year", with a link, so it can be
cooked on a free night, but it is off that week's shopping list. Nothing
else moves.

Options weighed (all $0; they differ only in effort and in how they read):

| Option | What happens to the day's recipe | Trade-off |
| --- | --- | --- |
| **Set aside (chosen)** | Shown under "Set aside this year", not shopped for | One rule that a printed page can state in a sentence. A plan slot that a moving holiday often lands on (the Thursdays of weeks 47 and 48) is skipped some years, so curators can put a dish there they don't mind missing. |
| Swap with the holiday recipe's home slot | Holiday recipes keep a home day in the plans; the displaced recipe moves there | Every recipe is cooked once a year, but two weeks' menus and shopping lists change for one holiday, the printed week pages are wrong in the years the holiday moves, and the book can't show a swap. |
| Push the rest of the week back a day | The week's later recipes each move a day | The last recipe spills into the next week, every later date in the week changes, and a Saturday shopping list made for one layout is wrong for the other. |
| Use a flex night | Each week names a leftovers or flex night that the displaced recipe moves to | Needs a new field on all 53 plans and still loses the flex night's recipe; worth revisiting if Jim wants a flex night anyway. |

A holiday can have up to seven recipes around its date, so "override a
week" is a holiday whose recipes cover the seven days around it.
Replacing a whole ISO week was not chosen, because holidays don't respect
ISO week edges: Christmas Eve 2028 is the Sunday of week 51 and Christmas
the Monday of week 52.

When two holidays put a recipe on the same date (Lunar New Year and Mardi
Gras both fall on 17 Feb 2026 and 13 Feb 2029), the one with the lower
`Priority:` wins and the other's recipe for that date is shown as "Also
Mardi Gras" with a link, not planned. A test computes every collision from
2026 to 2075 and fails if two colliding holidays share a priority.

### 3. The weekly menu, today's recipe and the shopping list

One new function, `calendar::resolve_week(iso_year, week)`, returns the
week as it will really be cooked: seven days, each either the plan's
recipe or a holiday's (with the holiday's name), plus the set-aside
recipes and any holiday notes. Every page that today reads the plan
directly goes through it instead: today's recipe, the sidebar, the plan
page and the shopping list. Holidays are looked up by date, in the ISO
year before, of and after the week, so a holiday whose recipes cross a
year edge works: New Year's Eve 2029 is the Monday of ISO week 1 of 2030.

Holidays never change a week's `Theme:`. The plan page shows a line such as
"Thursday is Thanksgiving" above the days instead, and week themes stay
holiday-free (a test fails a theme that names a defined holiday). Themes
written for one year's holidays are reworded when the content moves (see
Phases).

The shopping list is built from the resolved week, so it drops set-aside
recipes and adds holiday ones. Jim shops on Saturday for the next ISO week:
that plan is already chosen as the nearest occurrence of the week number
(`plan_week_dates`), which fixes the ISO year, and so which holidays fall
in it. On Saturday 20 Nov 2027 the list for week 47 has the turkey; on
Saturday 21 Nov 2026 the list for week 48 has it. A holiday's
`Shop ahead:` note shows on the list for the week before it, for things
like thawing a turkey or ordering a ham. URLs stay year-free
(`/plan/47`), as today.

### 4. 53-week years

Holidays are placed by date, so a 53-week year needs nothing special: in
2026 New Year's Eve lands on the Thursday of week 53, in 2027 on the
Friday of week 52. Week 53's plan is shown only in years that have one
(2026, 2032, 2037), as today. Because those years are rare, week 53 is an
**encore week** of seven favorites from elsewhere in the year (it already
repeats week 52's ham, soup and chicken marsala) and is never a holiday's
only home. This fixes today's gap where the New Year's Eve steak appears
only in 53-week years.

### 5. The printed book

The book ([`/book`](../../core/src/book.rs), COOK-014) has no year, so a
printed page must never say a holiday is in a given week. Recommended
layout:

1. **Title page**, with the edition's year (the holiday dates tables below
   start then).
2. **Introduction** (as today).
3. **How to use this book** (new, one page): a week runs Monday to Sunday
   and week 1 is the week with the year's first Thursday; a long year has a
   week 53, which repeats favorites; on a holiday, cook from the Holidays
   part and set the day's recipe aside.
4. **Contents** (new): each week's first page, then each holiday's page.
   This is how a reader finds "this week" in print.
5. **The weeks**: weeks 1 to 52, one recipe a page in day order, as today,
   with the running head `Week 48 · Thursday · <theme>`. No week page
   mentions a holiday.
6. **Week 53**: one page listing its seven encore recipes with their page
   numbers. No recipe is printed twice.
7. **Holidays** (new part), in calendar order by each holiday's earliest
   possible date (New Year first). Each holiday opens with one page: its
   name and intro, when it falls in words ("the fourth Thursday of
   November"), the weeks it can fall in ("week 47 or 48", worked out from
   the rule), its dates for the next ten years from the edition year, and
   its recipes with their days ("the day after") and page numbers. Then
   one page per recipe, with the running head
   `Thanksgiving · The day after`.
8. **Index**: recipe titles with page numbers, as today, holiday recipes
   included, plus each holiday's name as an entry pointing to its opening
   page. The index needs no week or year at all, because it points at
   pages.

Every new page kind goes through the same page-fit check in `book.spec.ts`
that fails a page running past its edge on a medium tablet; a ten-year
dates table is ten short lines.

Not chosen:

- **Inline at the usual week** (turkey printed in week 48): no new part,
  but in three of the next five years the page is in the wrong week, its
  running head says so in print, and the day's ordinary recipe has no page
  in that week.
- **Holidays part plus a cross-reference line on week pages** ("Thanksgiving
  often falls this week, see page 412"): helpful, but "often" is vague in
  print and it crowds the recipe page's fit. It can be added later without
  changing anything else.
- **No dates table** (only the rule in words): never goes out of date, but
  readers must work out Easter and Lunar New Year themselves. The edition
  year on the title page makes the table's age obvious, and the book is
  printed on demand, so each printing gets fresh dates.

## Phases

Each phase is an issue file in [`../../issues/`](../../issues/) under the
epic "Holidays", worked in order once Jim approves this plan.

1. **Date rules in core** (`holidays-date-rules`): `cookbook_core::holidays`
   with the `Date:` grammar, Easter and tables, tested against the dates
   above and published Easter dates.
2. **Holiday files** (`holidays-content-format`): `content/holidays/*.md`,
   the `data_md` parser, the content format page, and a build that accepts
   recipes that have no day number because they belong to a holiday.
3. **Resolved weeks** (`holidays-resolved-weeks`): `resolve_week`, the
   plan page's holiday line and "Set aside this year", today's recipe, the
   sidebar, the shopping list and its "Shop ahead" note, and a holiday page
   in the web app. Adds requirement COOK-015 ("Holidays land on their real
   date every year") with e2e tests on fixed clocks: Thanksgiving 2027 in
   week 47, New Year's Eve 2029 in week 1, Lunar New Year and Mardi Gras on
   17 Feb 2026.
4. **Move the holiday recipes** (`holidays-move-content`): write the eight
   holiday files, take their 13 recipes out of the weeks, write about 11
   new ordinary recipes for the empty slots (week 53's are picked from
   existing recipes), and reword the holiday themes of weeks 5, 7, 11, 22,
   47, 48, 52 and 53. Waits for the open week PRs
   ([#1471](https://github.com/jimhillr/monorepo/pull/1471),
   [#1479](https://github.com/jimhillr/monorepo/pull/1479)) to land.
5. **The book's holidays** (`book-holidays-part`): the how-to page,
   contents, week 53 page, Holidays part with opening pages and running
   heads, and holiday names in the index.

## Cost at scale

Only Cookbook uses this. It adds no vendor, no service and no database:
the rules are compiled into the static web app, and about 15 small
Markdown files add a few KB to the WebAssembly bundle.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 39 | $0 | Cloudflare Pages, 500 builds a month: unchanged (about 6 more PRs, once) | About 6 PRs once (phases 1 to 5, two for content), then nothing a month |
| 5x | 195 | $0 | Same; the holiday code stays in Cookbook | Same, unless another product wants holiday dates; then phase 1 moves into a shared library crate, about 1 PR |
| 100x | 3,900 | $0 | Same | Same |

## Downsides

- About 11 new recipes to write so the weeks stay full, and the recipes
  set aside on holidays are skipped those years.
- The book gets about 13 holiday recipe pages and 8 opening pages, plus
  three front pages, so roughly 24 more pages to print.
- A dates table for Lunar New Year has to be extended by hand every few
  decades; the eval warns well before.
- Holiday choices are Jim's household's, mostly US ones. Other households
  would want a different set; the files make that a content change, not
  code.

## Questions for Jim

1. Approve the design: holidays as dated recipes laid over a holiday-free
   year, the day's recipe set aside, and a Holidays part in the book
   ([decision 0001](../decisions/0001-holidays-are-dated-overrides.md)).
2. The holiday list above: anything to add (Mother's Day, Fourth of July,
   Super Bowl Sunday, Hanukkah, Passover) or drop? Defaults to the list
   above.
3. A ten-year dates table on each holiday page of the book, with the
   edition year on the title page? Defaults to yes.
