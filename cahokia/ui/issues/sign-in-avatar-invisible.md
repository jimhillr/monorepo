---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

The Sign in button's person icon is invisible in the earthy theme. Cahokia's `#navbar button` rule (ui/assets/styling/navbar.css) paints every button in the bar with `--ds-color-accent`, including design_system's AccountButton, whose avatar is drawn in the accent color: rgb(154, 70, 58) on rgb(140, 82, 59), about 1.1:1, so the button reads as a smudge beside small 12.8px text. Scope the rule to Cahokia's own buttons (or drop it) so AccountButton keeps its own styling, and check the button in all themes with the design-system axe spec. Found by the [live UX audit](../../docs/audits/2026-12-19-cahokia-live-ux.md).
