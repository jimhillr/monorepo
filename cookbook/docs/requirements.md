# Cookbook requirements

What the cookbook promises the people who cook from it. The format and the
rules are in [standards/docs/evals.md](../../standards/docs/evals.md); the
evals that check each requirement are in [evals.toml](../evals.toml).

Drafted by an agent on 2026-11-26 from the README, `content/intro.md`,
`ISSUES.md` and the goals slide of the
[2026-11-25 deep review](../../docs/reviews/2026-11-25-cookbook/deck.md).
Signed-in features (that deck's goal 6) are left out until Jim decides what
they are.

## COOK-001: There is a recipe for every day of the year

- Priority: must
- Why: The cookbook is one recipe a day, so today's recipe must always be
  there.
- Accept: days 1 to 365 each open a recipe with a title, ingredients and
  steps; the "today" links open today's recipe on every date, reusing day
  365 on 31 December of a leap year; a day outside 1 to 365 shows a clear
  error with a way home.

## COOK-002: Every week has a meal plan with a shopping list

- Priority: must
- Why: Jim plans and shops a week at a time.
- Accept: weeks 1 to 53 each open a plan with seven recipes dated Monday to
  Sunday of that ISO week, and a shopping list for those that are real
  recipes (placeholders are left out); a week outside 1 to 53 shows a clear
  error with a way home.

## COOK-003: The shopping list adds up

- Priority: should
- Why: A list that drops repeated quantities sends Jim to the shop for the
  wrong amounts.
- Accept: each ingredient appears once with its quantities summed per unit,
  even when recipes name it in other words ("onions" and "1 large onion",
  "parsley" and "chopped fresh parsley"); the items to buy are grouped by
  aisle (produce, meat and seafood, dairy and eggs, bread and bakery,
  pantry, spices, frozen) in that order; and staples (oil, salt and
  pepper, garlic) are listed separately.

## COOK-004: The cookbook is easy to use on a phone

- Priority: should
- Why: Jim cooks from his phone.
- Accept: at 375 px wide there is no sideways scrolling and the header fits
  on one row; the sidebar is hidden by default and opens and closes from the
  menu button.

## COOK-005: Every page is accessible

- Priority: must
- Why: Anyone, including people using a screen reader or keyboard, should be
  able to cook from it.
- Accept: the home, recipe, plan and not-found pages have no WCAG 2 A or AA
  violations found by axe, and the menu button reports whether the sidebar
  is open.

## COOK-006: It is easy to move between today, recipes and plans

- Priority: should
- Why: Most visits are "what's for dinner today" or "what's this week".
- Accept: every page has Home, Recipes and Plans links (in the header, or
  in the sidebar below 768 px wide), the home page links to today's recipe
  and this week's plan, the sidebar lists this week's recipes and nearby
  plans, and each recipe links to the previous and next day. Today's
  recipe is the one this week's plan puts on today's date, so the home
  page, the Recipes link, the sidebar and the plan agree.

## COOK-007: The recipes are real and varied

- Priority: should
- Why: The cookbook is Jim's; generated templates aren't worth cooking from.
- Accept: no two days share a recipe title, recipes span breakfast, lunch,
  dinner and dessert across many cuisines, and each one reads as a real dish
  a person could cook from its ingredients and steps.

## COOK-008: Each week has a theme and lists its staples

- Priority: could
- Why: The intro promises weekly themes and kitchen staples.
- Accept: each plan names its theme and lists the staples the week assumes
  are in the kitchen.

## COOK-009: Jim can rearrange which recipes are in a plan

- Priority: could
- Why: Plans should follow what Jim wants to cook, not a fixed year.
- Accept: Jim can move a recipe to another day or week, and links to the
  recipe still work afterwards.

## COOK-010: Every recipe says how close it is to the book

- Priority: should
- Why: The content is the product and will become a book (Jim,
  2026-11-28), so progress toward it must be a count anyone can take.
- Accept: every recipe file states one of `placeholder`, `draft`, `tested`
  or `book-ready`, as written in [content-format.md](content-format.md),
  and an unknown or missing status fails CI. The public site says plainly
  when a recipe is a `placeholder`, on its page and in its week's plan, so
  nobody cooks or shops from one (Jim, 2026-12-06: "This week's menu was
  not useable").

## COOK-011: Only the curators can use the management app

- Priority: must
- Why: The content is the product, and only Jim and his wife curate it
  (Jim, 2026-11-28: "Only they should be able to auth").
- Accept: the management app shows the content and accepts changes only for
  someone the app's own server has checked holds the `manage:cookbook`
  permission; anyone else sees "You can't use this app" or a sign-in page,
  and any answer from the server but a curator's lets nobody in.

## COOK-012: The curators can see how far the book has come

- Priority: should
- Why: Progress toward the book should be a number the curators see at a
  glance, not a count they take by hand.
- Accept: the management app shows how many recipes have each status, how
  many of the 365 are book-ready, which weeks are complete, and lists the
  recipes of any one status.

## COOK-014: The book previews exactly as it prints

- Priority: should
- Why: The content will become a printed book, and Jim wants to see it
  page by page before it goes to print (Jim, 2026-12-12: "one recipe per
  page with an intro and index ... an interactive viewer in the app so I
  can preview exactly what I would look like when printed. Each recipe
  should fit cleanly on a medium sized tablet without scrolling").
- Accept: `/book` shows a title page, the intro, one page per written
  recipe in day order and an alphabetical index, one 7 x 10 inch page at a
  time scaled to the window, and printing gives the same pages at trim
  size. A recipe page fills a 10 to 11 inch tablet held upright without
  scrolling, and a page whose content runs past its edge fails CI.

## COOK-016: The recipes are safe to cook from

- Priority: must
- Why: A reader with celiac disease or an allergy trusts the tags, and
  undercooked chicken or pork makes people ill. The 2026-12-12 adversarial
  review (AR-04, AR-05) found `gluten-free` on recipes with soy sauce and
  flour tortillas, 33 meat recipes with no safe temperature, and no
  allergens anywhere.
- Accept: no recipe that isn't a `placeholder` carries a diet tag
  (`gluten-free`, `dairy-free`, `egg-free`, `nut-free`, `vegetarian`,
  `vegan`, `pescatarian`) that one of its ingredients contradicts, either
  side of an "or" counting; every one with raw poultry, ground meat, pork,
  beef, lamb, veal or fish states the USDA safe internal temperature in a
  `Safe Temperature:` line; the recipe page and the book page list the
  major allergens worked out from the ingredients; the recipe page says
  they are a guide and says when a recipe is not yet kitchen-tested. CI
  fails a recipe that breaks a rule ("Safety checks" in
  [content-format.md](content-format.md)).
