# 0003. Our own icon set, drawn in the jimhillr look

- Status: Accepted (Jim, 2026-12-12: chose "Approve the look" over
  redrawing icons or using an open source set, after the preview sheet)
- Date: 2026-12-12
- Deciders: Jim
- Asked by: Jim, 2026-12-12: "many of our apps use dated material UI
  iconography. Can we create our own iconography in design system based
  on our www aesthetic?"
- Number: project-local, the third in design_system.
- Related: [icons.md](../icons.md) (the rules),
  [favicons.md](../favicons.md) (the favicon system the set shares its
  mark with), the jimhillr theme (`tokens/themes/jimhillr.toml`).

## Context

No app loads a Material icon font today; what reads as dated is the mix
our apps draw icons with: emoji (🍳 📅 ⏱️ 🔥 🍽️ in Cookbook) and Unicode
symbols (☰ ⋮ ✓ ← → ☀ ☾ in Blue Eel, Cahokia, Cookbook, Bear Down and the
design system's own light/dark switch). Each device draws these in its own
font, at its own weight and size, often in full color, so the same
control looks different on every phone and nothing like the jimhillr site.

## Options

1. **Keep emoji and symbols.** $0 and no work, but the look Jim asked to
   replace stays, and screen readers read some of them aloud ("black
   telephone", "trigram for heaven").
2. **Adopt an open source set** (Lucide, Phosphor, Tabler: MIT or ISC).
   Hundreds of icons for free, but they look like every other app's, add a
   dependency to audit and keep, and still need our accent and theme rules
   on top.
3. **Draw our own small set** on one grid, in the jimhillr look, as inline
   SVG in a dependency-free crate. A few dozen icons cover every use today;
   new ones are drawn when an app needs them.

## Decision

Option 3. `design_system_icons` holds the set (44 icons at first: the
ones our apps use today, the account and sign-in icons for the avatar
control, and the common actions), `design_system_dioxus::Icon` draws them
in Dioxus apps, and `css/icons.css` (part of `base.css`) lets each theme
restyle them. The rules are in [icons.md](../icons.md). Each app moves
over in its own issue, and a later check stops new emoji and symbol
icons.

## Cost at scale

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 27 (about 10 web apps, 5 with icons to swap) | $0 | None: about 15 KB of source; an app ships only the icons it uses, each under 400 bytes inline | 1 session for the set, then a small part of a session for each app's swap |
| 5x | 135 (about 50 web apps) | $0 | None | About 1 session a year drawing icons new apps ask for |
| 100x | 2,700 (about 1,000 web apps) | $0 | None; inline SVG adds nothing to hosting or requests | A few sessions a year; the set may need an owner to keep it consistent |

## Consequences

- Every app's icons look the same, follow the theme and pass the
  contrast and accessible-mode rules.
- Icons are inline SVG, so they need no request, no font and no
  `unsafe-inline` in a Content Security Policy.
- The set grows only by drawing; a request for an icon we don't have is
  a small design task, not a dependency.

## Downsides

- **Fewer icons than a library.** An app that needs an unusual icon
  waits for it to be drawn. Most needs are covered by the first set.
- **Drawing is a skill.** An agent-drawn icon can look off at 16 pixels;
  the preview sheet and screenshots in each PR are the check, and Jim's
  eye the last word.
