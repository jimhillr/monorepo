---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

The design system now has a `jimhillr` theme, the look of the public jimhillr site, and it is the default for every app that doesn't choose another (Jim, 2026-12-08: "all of our apps look like that by default unless we override the theme"; [design_system README](../../design_system/README.md#jimhillr-components)). Cahokia names `earthy` in [ui/src/lib.rs](../ui/src/lib.rs) and [web/index.html](../web/index.html). If earthy was not a deliberate brand choice for Cahokia (Cookbook's was), switch `DEFAULT_THEME` and `data-theme` to `jimhillr`, or extend it in a `design/theme.toml` with Cahokia's own accent, and check the family tree's colours still read in light, dark and accessible mode.
