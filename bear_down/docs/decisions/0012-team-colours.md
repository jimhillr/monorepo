# 0012. Each team's own colours

- Status: Accepted
- Date: 2026-12-05
- Builds on: [0011](0011-any-team.md)

## Context

Decision 0011 let a fan pick any team but kept the Chicago Bears' navy and
orange for everyone, and listed per-team colours as a follow-up. After the
broadcast reskin landed (#1128, #1129), Jim, 2026-12-05: "The bear_down
reskin looks pretty great, but I thought each team was going to get it's
own color." The reskin deferred the work to a design system issue (team
accent variants) to keep its pull requests reviewable.

## Decision

- **One theme, 31 variants.** The design system gains `[variants.<id>]`
  tables in an app theme (`design_system/README.md`, "Variants"). A variant
  may set only the accent family and the hero band: `accent`,
  `accent-hover`, `accent-soft`, `on-accent`, `focus`, `link`, `hero` and
  `on-hero`. `web/design/theme.toml` has one per team except the Bears, whose
  colours are the theme itself.
- **Picked with the team.** Choosing a team (or opening `?team=GB`) sets
  `data-variant="gb"` on `<html>`; the Bears remove it. The page, text and
  status colours stay the Bears theme's, so every team reads the same.
- **Checked like every theme.** `design_system_cli check` runs every
  contrast pair on every variant in light, dark, accessible light and
  accessible dark (AA, and AAA in accessible mode), and fails CI if one
  misses. Each team's colours keep its hue and are darkened or lightened
  until they pass, so gold accents read as a darker gold on the light page.
- **Colours only.** No logos, marks or wordmarks, as before.
- **Another theme wins.** A fan who picks a standard theme under
  "Appearance" gets that theme; the variant applies only to "bears".

## Cost at scale

| Scale | Money | What binds | Build effort |
| --- | --- | --- | --- |
| Now (32 teams, about 30 projects) | $0. No service; the colours are CSS inside the page. | Page weight: the theme CSS grows from about 13 KB to 114 KB (about 9 KB more gzipped), on top of a wasm that [#1140](https://github.com/jimhillr/monorepo/pull/1140) shrinks from 598 KB to 261 KB gzipped | This PR |
| 5x (about 150 projects) | $0. Other apps can add variants the same way. | The same per app that uses them | A variants table per app |
| 100x (about 3,000 projects) | $0. | Contrast check time grows with variants (152 combinations now, under a second) | None |

## Downsides

- The variant CSS ships in the page for all 31 teams, though a fan sees one.
  If page weight matters more later, variants can move to one small CSS file
  per team loaded on demand.
- Tuned colours are close to, not the same as, each team's published
  colours where those fail contrast (most golds and light blues on white).
