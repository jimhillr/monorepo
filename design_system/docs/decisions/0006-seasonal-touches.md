# 0006. Seasonal touches in the header, one shared set every app may use

- Status: Proposed (waiting on Jim's approval of the PR)
- Date: 2026-12-25
- Deciders: Jim
- Asked by: Jim, 2026-12-24: "I just noticed Claude has snow falling in its
  app. I love seasonal tweeks like that. We should build seasonal options <!-- spellchecker:disable-line -->
  into our design system so our apps know on specific days or seasons to
  have subtle indications of that."
- Number: project-local, the sixth in design_system.
- Related: [Cookbook 0001](../../../cookbook/docs/decisions/0001-holidays-are-dated-overrides.md)
  (holiday recipes on their real dates, a separate need: it lays recipes
  over a plan year and has movable holidays),
  [standards 0018](../../../standards/docs/decisions/0018-feature-flags.md)
  (every flag can be on for chosen people).

## Context

No app marks the time of year. The touch has to stay subtle, work in every
theme, light and dark, and under a Content Security Policy with no inline
styles, and never get in the way of what people came to do.

## Options

All cost $0 a month.

1. **Snow over the whole page**, as in Claude's app. The most noticeable,
   but it moves over text people are reading, and motion that lasts more
   than 5 seconds needs its own stop button (WCAG 2.2.2).
2. **A seasonal color theme.** Quiet, but every one multiplies the contrast
   checks and fights the apps' own themes.
3. **A few small shapes that fall inside the header, then rest there
   (chosen).** Off the page's content, still in under 5 seconds, drawn in
   the theme's own colors.

## Decision

1. **One calendar.** `design_system_seasons::Occasion::on(month, day)` gives
   every date a season (whole months: winter from December, spring from
   March, summer from June, autumn from September) or a special day that
   wins over it: New Year (December 31 and January 1), Valentine's Day,
   Independence Day and Halloween. Adding a fixed day is one variant and
   one shape.
2. **One look.** Fourteen small shapes (snowflakes, petals, suns, leaves,
   sparks, hearts, bursts, bats) fall as the app opens and rest on the
   header's lower edge (`css/seasons.css`, in `base.css`). A test holds the
   motion under 5 seconds.
3. **It yields.** At rest from the start with reduced motion; gone in
   accessible mode, with more contrast asked for, in forced colors and in
   print; hidden from screen readers; takes no presses and no room.
4. **It is private.** The date is the device's own. It asks for, stores and
   sends nothing, and never asks where someone is.
5. **Each app opts in, behind a per-person flag.** `SeasonalTouch { on }`
   goes first in the app's header. Blue Eel is first, since it already has
   per-user flags, and never shows it on a practice page or in a learner's
   session.

## Cost at scale

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 41 (about 10 web apps) | $0 | None: about 5 KB of CSS in a sheet apps already load, no requests | This PR, then a small part of a session for each app |
| 5x | 205 (about 50 web apps) | $0 | None | A small part of a session for each new app |
| 100x | 4,100 (about 1,000 web apps) | $0 | None | Same for each app; one shared look to keep |

## Downsides

- **Seasons are the northern hemisphere's.** Someone in Sydney sees snow in
  December. Fixing it means guessing where they are, so it waits until an
  app has many people there.
- **The special days are the ones common in the United States**, where our
  users are. Movable ones, such as Thanksgiving and Easter, are left out.
- **Motion can still distract**, which is why it is short, stays in the
  header and is kept off pages where people concentrate.

## Follow-up

Issue files in [`../../issues/`](../../issues/) and each app's own:
showing it to everyone, and Bear Down and Cookbook adopting it.
