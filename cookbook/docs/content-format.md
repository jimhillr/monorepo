# Content format

The cookbook's content is the product and will become a book (Jim,
2026-11-28, [roadmap](roadmap.md)). This page is the format that content is
written in: one Markdown file per recipe and one per weekly plan, in
[`../content/`](../content/). The parser is `cookbook_data_md`
([`data_md/src/parse.rs`](../data_md/src/parse.rs)); the data model is
`Recipe` and `Plan` in `cookbook_core`.

Write by hand, or let the management app write the files for you once it
exists. Either way the files are the source of truth, reviewed as pull
requests like code.

## Recipe files

A recipe lives in `content/<uuid>.md`, named after its UUID.

```markdown
# Sourdough Sandwich Loaf

UUID: 550e8400-e29b-41d4-a716-446655440000
Status: tested

A soft, tangy loaf for the week's sandwiches.

Prep Time: 30 minutes
Cook Time: 45 minutes
Servings: 12
Yield: one 9-inch loaf
Source: Grandma Hill's recipe card, about 1972
Tags: bread, american, day-12

## Equipment

- 9-inch loaf pan
- Dutch oven

## Ingredients

- 500 g bread flour
- 350 g water

## Instructions

1. Mix the flour and water and rest for an hour.
2. Bake for 45 minutes.
```

### Fields

Field lines go between the title and the first `## ` section, one per line,
in any order. Anything else there is the description.

| Field | Required | Format | Meaning |
| --- | --- | --- | --- |
| Title | yes | the first `# ` heading | The recipe's name as printed. |
| `UUID:` | yes | an RFC 4122 UUID | The recipe's identity. Plans point at it, so it never changes. A file without a valid one is not loaded. |
| `Status:` | yes in `content/` | `placeholder`, `draft`, `tested` or `book-ready` | How far the recipe is on its way into the book (below). |
| `ID:` | no | text | A legacy ID such as `day-1`, kept while old links use it. |
| Description | no | paragraphs | The headnote: what the dish is and why it's here. |
| `Prep Time:` | no | a time (below) | Hands-on time. |
| `Cook Time:` | no | a time (below) | Time on the heat or in the oven. |
| `Start Ahead:` | when a step waits 4 hours or more | a time (below) | The least time before cooking the dish has to be started, for a brine, a long marinade or a night in the fridge. The recipe page, the plan and the book tell the reader to start the night before. |
| `Servings:` | no | a whole number | How many people it feeds. |
| `Yield:` | no | text | What it makes, in words, when servings don't say it: `24 cookies`, `one 9-inch loaf`, `1 quart`. |
| `Source:` | no | text | Who or where the recipe came from, credited in the book. Name the person and, for a published recipe, the book or page and a link. |
| `Safe Temperature:` | yes for raw meat or fish | text naming `<n>°F` | The USDA safe internal temperature for the recipe's raw meat or fish, such as `165°F (74°C) for the chicken`. Required by the safety checks below. |
| `Tags:` | no | comma-separated | Meal, cuisine and diet, plus the `day-<n>` tag of the day it holds. `leftovers` marks a recipe made from an earlier dinner: the shopping list leaves off its "cooked" or "leftover" meat when an earlier recipe that week buys that meat. |

A time is `<n> minutes`, `<n> hours` or `<n> hours <n> minutes`, in whole
numbers: `45 minutes`, `2 hours`, `3 hours 30 minutes`. Any other wording
(`1.5 hours`, `2-3 hours`, a bare `45`) fails CI
(`test_load_example_recipes` in `data_md`) rather than show readers a wrong
time. The site and the book show times of an hour or more in hours
(`3 h 30 min`), however the file writes them.

### Sections

| Section | Format | Meaning |
| --- | --- | --- |
| `## Equipment` | `- ` list | Tools beyond a basic kitchen: a stand mixer, a Dutch oven, a thermometer. Leave it out when a pan and a knife will do. |
| `## Ingredients` | `- ` list | One ingredient a line, quantity first (`2 cups flour`), so the shopping list can add them up. |
| `## Instructions` | `1. ` list | One step a line, in order. |

Any other `## ` section, such as `## Notes`, is kept in the file but not
read yet.

### Recipes found on the web

The placeholders are being replaced with real recipes found on the web
(Jim, 2026-12-06: "365 diversified recipes ... A mix of different cultures
and styles while not requiring any super specific ingredients that a
typical American grocery store wouldn't have"). A recipe's wording is its
author's work, so:

- **Write it in our own words.** Take the dish and its proportions from the
  source; write the headnote and every step fresh. Never paste a page's text.
- **Credit the source** in `Source:` as `Inspired by <author or site>,
  <recipe title> (<link>); written in our own words, not yet
  kitchen-tested`. The credit stays when a curator tests the recipe.
- **Mark it `draft`**, never `tested`: only a curator who cooked it sets that.
- **Pass the safety checks** below: a `Safe Temperature:` line for raw
  meat or fish, and only the diet tags the ingredients allow.
- **Everyday ingredients only**, the kind a typical American supermarket
  carries, with the quantity first so the shopping list adds them up.
- **Vary the week**: different cuisines, proteins and techniques across the
  seven days, a quick dish midweek and a slower one at the weekend, and a
  real `Theme:` for the week.
- **One week per pull request** when replacing or adding recipes.

### Status

Every recipe file in `content/` states its status, so progress toward the
book is a count anyone can take from the files. The statuses, in order:

| Status | Meaning | Who sets it |
| --- | --- | --- |
| `placeholder` | Generated filler that holds a day's place until a real recipe replaces it. All 365 recipes started here on 2026-11-28. The public site marks it "Not a real recipe yet" and leaves it off the shopping list. | The generator |
| `draft` | A real recipe written down, not yet cooked from this text. | A curator writing it |
| `tested` | A curator cooked it from this text and it worked. | A curator, after cooking it |
| `book-ready` | Tested, edited, with its source credited: ready to print. | A curator, at the final edit |

An unknown status fails the build
(`test_load_example_recipes` and
`test_every_recipe_file_states_a_known_status` in `data_md`), so a typo
never hides a recipe from the count. Outside `content/`, a file without a
`Status:` line is read as `draft`.

Recipe titles in `content/` are also ratcheted toward zero duplicates for
COOK-007 (`test_duplicate_recipe_titles_do_not_increase` in
[`data_md/tests/integration_test.rs`](../data_md/tests/integration_test.rs)):
adding a duplicate title fails CI, and replacing duplicate placeholder
recipes requires lowering `DUPLICATE_TITLE_BASELINE` so the count strictly
shrinks to zero.

## When to start

A recipe with a step that waits 4 hours or more with nobody cooking ("chill 4
hours or overnight", "refrigerate overnight", which counts as 8 hours) has a
`Start Ahead:` line at least that long, so nobody finds out at step 1. A step
that gives a shorter choice ("at least 1 hour, or overnight") needs none, and
neither does a slow cooker or a braise, whose hours are in `Cook Time:`.
`test_every_recipe_that_waits_says_when_to_start` in `data_md` fails a recipe
that leaves it out (`cookbook_core::start_ahead`).

## Safety checks

Every recipe that isn't a `placeholder` passes these checks, in
`cookbook_core::safety` ([`core/src/safety/`](../core/src/safety/)), run by
`test_every_recipe_passes_the_safety_checks` in `data_md`, so a failing
recipe fails CI (COOK-016 in [requirements.md](requirements.md)):

- **Diet tags match the ingredients.** `gluten-free`, `dairy-free`,
  `egg-free`, `nut-free`, `vegetarian`, `vegan` and `pescatarian` each rule
  out a list of foods, and no ingredient line may name one. Both sides of
  an "or" count, so "corn or flour tortillas" isn't gluten-free. Name a
  substitute outright to keep the tag: "gluten-free soy sauce or tamari",
  "vegetarian Worcestershire sauce". Mixes and sauces that often hide a
  ruled-out food count too: miso, bouillon, taco seasoning and enchilada
  sauce aren't `gluten-free` unless the line says so, marshmallows aren't
  `vegetarian`, and tzatziki and chocolate chips aren't `dairy-free`.
- **Raw meat and fish state a safe temperature.** A recipe with raw
  poultry, ground meat or fresh sausage, pork, beef, lamb, veal or fish
  has a `Safe Temperature:` line whose hottest `°F` reaches the USDA
  minimum ([chart](https://www.foodsafety.gov/food-safety-charts/safe-minimum-internal-temperatures)):
  165°F (74°C) for poultry, 160°F (71°C) for ground meat and fresh
  sausage, 145°F (63°C) for pork, beef, lamb and veal (then rest 3
  minutes) and for fish. A whole fully cooked ham is reheated to 140°F
  (60°C) when it was packaged in a USDA-inspected plant and 165°F (74°C)
  otherwise ([USDA on hams](https://www.fsis.usda.gov/food-safety/safe-food-handling-and-preparation/meat-catfish/hams-and-food-safety)),
  and its recipe gives both. Broth and other canned, cooked, cured and
  smoked meat don't count. Write each meat, hottest first:
  `165°F (74°C) for the chicken; 145°F (63°C) for the pork, then rest 3 minutes`.
- **A step that stops sooner says so.** When a step stops below the USDA
  minimum (`130°F for medium-rare`), cooks to "medium-rare" or "for rare"
  with no number, or leaves eggs "runny" or "still soft", the recipe page
  and the book name the step under the safe temperature. For whole cuts of
  beef, lamb and veal, for fish and for eggs, the note says it is a choice
  and who should cook it through; for poultry, pork and ground meat it says
  to keep cooking. Nothing is typed by hand. When resting finishes the job,
  say so in the steps: "they will rise to 145°F".
- **What a step serves is an ingredient.** A step or headnote that says to
  serve bread, rice, sour cream or another food, or a step that names an
  allergen, needs an ingredient line for it, so the shopping list and
  "Contains" both have it. Give each food its own line, ending "to serve"
  (`1 crusty loaf, to serve`), with "(optional)" after it for a
  suggestion, because the shopping list drops what follows a comma. On a
  recipe with a diet tag, suggest something the tag allows.
- **Allergens come from the ingredients.** The nine major US allergens
  (milk, eggs, fish, shellfish, tree nuts, peanuts, wheat, soy, sesame),
  and mollusks (clams, mussels, oysters, scallops, squid), which many
  people who avoid shellfish avoid too, are worked out from the ingredient lines, never typed by hand, and shown
  as "Contains: ..." on the recipe page and its book page. There is no
  `Allergens:` field to fall out of date.
- **"Check the label for" is what isn't certain.** Bought products that
  usually or often hold an allergen the line doesn't name, such as shrimp
  in red curry paste or egg in brioche, are listed in
  [`labels.rs`](../core/src/safety/labels.rs) and shown on a second line.
  When unsure whether a product often holds one, list it.

The word lists are for everyday supermarket ingredients. When a check
misses a food or flags one wrongly, fix the list in `core/src/safety/` with
a test, not the recipe.

The recipe page shows the temperature and allergens above the
ingredients, says they are a guide to check against labels, and marks a
`draft` "not yet kitchen-tested".

## Plan files

A plan lives in `content/week-<n>.md` and puts seven recipes on the days of
ISO week `<n>`, Monday to Sunday.

```markdown
# Week 1 Plan

Meal plan for ISO 8601 week 1.

Week: 1
Theme: Cozy winter weeknights
Recipe UUIDs: <monday>, <tuesday>, <wednesday>, <thursday>, <friday>, <saturday>, <sunday>

## Staples

- Olive oil
- Kosher salt
- Black pepper
- Garlic
```

| Field / Section | Required | Format | Meaning |
| --- | --- | --- | --- |
| `Recipe UUIDs:` | yes | comma-separated UUIDs | Exactly seven recipe UUIDs, Monday first. |
| `Theme:` | yes in `content/` | text | Free-text weekly theme (season, cuisine, or cooking focus), shown at the top of the plan page. A theme containing `(placeholder)` is not shown. |
| `Week:` | no | a whole number | The ISO week, which the file name already gives. |
| `## Staples` | yes in `content/` | `- ` list | Kitchen staples the week's recipes assume are already on hand, shown above the shopping list with the amounts the recipes use; the shopping list leaves them out. |

Every plan file in `content/` states a `Theme:` and a `## Staples` list
(`test_every_plan_file_has_a_theme` in `data_md`). All 53 plans started with
placeholder themes and staples until curated.

The `Year:` and `Days:` lines and the `## Recipe Days` list in today's plan
files are left from the day-numbered layout and aren't read. The plan's
dates are always the current year's ISO week.

Week 53 comes only in years with 53 ISO weeks (2026, 2032, 2037). It is an
**encore week**: dishes brought back from other weeks, so it needs no recipes
of its own. A dish comes back only when its two weeks are at least 12 weeks
apart, across the new year too
(`test_no_recipe_is_planned_again_within_a_season` in `data_md`). Until
[holidays move out of the plans](../issues/holidays-move-content.md), its
Thursday holds the New Year's Eve steak, which is in no other week.

## Other files

`content/intro.md` is the book's introduction, shown on the home page.
