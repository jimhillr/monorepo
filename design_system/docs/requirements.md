# design_system requirements

What the design system promises the apps that use it and the people who
use those apps. The format and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md); the evals that
check each requirement are in [evals.toml](../evals.toml).

Drafted by an agent on 2026-11-27 from the README, the
[design system plan](plans/2026-11-design-system.md),
`docs/contrast.md` and the existing tests. design_system has no deep review
yet, so these are a first guess at Jim's intent. Its production surface is
the preview site, <https://jimhillr-design-system.pages.dev>; the apps that
use the tokens check their own pages.

## DSGN-001: Every theme is readable for everyone

- Priority: must
- Why: Every app in the repo gets its colours from here, so one bad
  contrast pair would make text hard to read across all of them.
- Accept: every combination (every theme, light and dark, accessible
  mode off and on) meet WCAG 2.2 AA contrast, and AAA in accessible mode,
  for text, links, controls, focus rings and status colours; accessible
  mode also changes more than colour (larger text and targets); the
  check fails CI before a failing theme can merge.

## DSGN-002: An app theme can't make an app harder to use

- Priority: must
- Why: Apps like bear_down want their own brand colours, but a brand
  must never undo the accessibility the standard themes promise.
- Accept: an app's `design/theme.toml` extends a standard theme and
  overrides only primitives, semantic colours, fonts, radii and shadows;
  changing spacing, target sizes or focus rings is refused; its
  combinations pass the same contrast rules, so a brand colour that fails
  (such as the Bears orange on navy) fails the check.

## DSGN-003: People can pick a theme, and the choice sticks

- Priority: should
- Why: People read better in the scheme and contrast they choose, and
  shouldn't have to pick again on every visit.
- Accept: the theme picker offers the app's themes, light, dark or
  system colours, and accessible mode on, off or system; the choice is
  saved in `localStorage` and applied on the next visit; without a choice
  the page follows `prefers-color-scheme` and `prefers-contrast`; it works
  under a strict Content Security Policy with no inline script.

## DSGN-004: Apps, games and tools get the same values

- Priority: should
- Why: One source of truth means a game's colours match its web page and
  nothing drifts.
- Accept: the generated CSS, JSON (DTCG format) and Rust palette all hold
  the same value for every token and theme, and the generated files in the
  repo are up to date with the token sources.

## DSGN-005: The preview site shows every combination

- Priority: could
- Why: Jim and app authors compare themes side by side before picking or
  changing one.
- Accept: the preview site has one panel for each of the 20 combinations,
  showing text, links, buttons, inputs, focus rings, status colours,
  surfaces, the data palette and the type scale; it loads only its own
  files.

## DSGN-006: Every app looks like jimhillr unless it chooses otherwise

- Priority: should
- Why: Jim, 2026-12-08, on the public jimhillr site: "Can we encode that
  into our design system such that all of our apps look like that by
  default unless we override the theme?"
- Accept: the jimhillr theme (warm paper, a night-sky hero, coral accent,
  sky-blue links, rounded cards and pill buttons) is the first standard
  theme and the default wherever an app names none (`Stylesheets`,
  `theme.js`); `base.css` has its components (`.ds-btn`, `.ds-card`,
  `.ds-grid`, `.ds-app-icon`, status `.ds-pill` tones, `.ds-band`,
  `.ds-sunrise`, `.ds-tile`) built only on tokens and the jimhillr mark's
  fixed colours; an app keeps its own look by naming another theme or
  extending this one; and the public jimhillr site is built from them.

## DSGN-007: People can see whether an app will keep running, untracked

- Priority: should
- Why: Jim, 2026-12-13: "a tiny bar at the top of the header that shows
  our runway", and a way "to click it to understand what it is".
- Accept: `RunwayBar` shows the app's level as a strip whose accessible
  name says it in words; pressing it opens an explainer that says why,
  that the app is free and where the money goes; red for money alone never
  says the app may stop; an API answer or the host's daily limit error
  turns it red at once; it asks only the
  product's own API (`GET /v1/health`), once, and stores nothing; its colours meet 3:1 (4.5:1 in accessible
  mode) in every theme.

## DSGN-008: An app can mark the season without getting in the way

- Priority: could
- Why: Jim, 2026-12-24: "our apps know on specific days or seasons to have
  subtle indications of that."
- Accept: every date has a season or special day; `SeasonalTouch` marks it
  with small shapes inside the header that are still within 5 seconds, and
  at rest from the start with reduced motion; it is hidden from screen
  readers and gone in accessible mode; it reads only the device's date and
  asks for, stores and sends nothing; a page built ahead shows no season.

## DSGN-009: Every site and product can show a copyright line that stays current

- Priority: should
- Why: Jim, 2026-12-28: "we should have a copyright mention on every one of
  our sites and products", for "the current year".
- Accept: `SiteFooter` ends with the copyright line, and `Copyright` puts
  it anywhere else; the year is read from the clock when the line is drawn,
  so it changes on New Year's Day without a release; a Worker can bring the
  year of a page built ahead up to date (`with_year`); the holder's name is
  written in one place; and the preview site shows the line.
