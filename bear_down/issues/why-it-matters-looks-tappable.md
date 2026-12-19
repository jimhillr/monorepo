---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Since the reskin (#1129), the collapsed **Why it matters** on games 3 to 14 has no disclosure arrow: `.why-disclosure summary` in `web/src/style.css` sets `display: inline-flex`, which drops the `<summary>`'s built-in marker, and nothing replaces it, so it reads as a plain heading (screenshots in the audit inbox). It also says "(6 channels)", the simulator's word, which a fan wouldn't use. Add a chevron that turns when open (a CSS `::before` or an inline SVG, with `aria-hidden`), consider a taller tap area (the summary measures 27 px tall: within WCAG's 24 px minimum, which is the bears theme's `--ds-target-min`, but under the 44 px most of the design system's themes use), and say "Why it matters: 6 reasons" or similar. The [user guide](../docs/user/README.md#how-to-read-this-weeks-rooting-list) promises it is "one tap away". Found by the bear_down actor's live-ux audit: [report](../docs/audits/2026-12-05-bear_down-live-ux.md).
