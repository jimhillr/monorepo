---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

Swap Cahokia's Unicode icons for the jimhillr icon set ([rules](../../design_system/docs/icons.md)): the ☰ sidebar toggle in `web/src/main.rs` becomes `Icon { name: IconName::Menu, label: "Menu" }` (it has no accessible name today), and the + and − zoom buttons in `ui/src/family_tree.rs` become `Plus` and `Minus` (their aria-labels stay). Put before and after screenshots in the PR.
