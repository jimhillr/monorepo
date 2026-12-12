---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

Swap Cookbook's emoji and Unicode icons for the jimhillr icon set ([rules](../../design_system/docs/icons.md)): the three hamburger spans in `web/src/components/header.rs` become `Icon { name: IconName::Menu }` with the button named "Menu"; the 🍳 and 📅 card icons in `web/src/components/home.rs` become `Pot` and `Calendar`; ⏱️, 🔥 and 🍽️ in `web/src/components/recipe.rs` become `Timer`, `Flame` and `Servings`; and the ← and → in the day and back links (`recipe.rs`, `plan.rs`) become `ArrowLeft` and `ArrowRight`. Icons beside words stay unlabelled; update the render tests that match the old characters, and put before and after screenshots in the PR. Jim, 2026-12-12: "many of our apps use dated material UI iconography."
