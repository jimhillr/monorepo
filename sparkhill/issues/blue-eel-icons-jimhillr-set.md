---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

Swap Blue Eel's Unicode icons for the jimhillr icon set ([rules](../../design_system/docs/icons.md)): ☰ and ⋮ in `blue_eel/src/main.rs` and the matching placeholders in `blue_eel/index.html`, the ✓ Done button and its "Press ✓" hint in `blue_eel/src/components/practice.rs` (the hint should show the same icon, not the character), and "← All letters" in `blue_eel_manage/src/letters.rs`. blue_eel_manage already uses `design_system_dioxus`, so it takes `Icon { name: IconName::ArrowLeft }`. blue_eel doesn't use the design system yet (design system phase 5): either adopt `design_system_dioxus` first or depend on the dependency-free `design_system_icons` crate and inline `svg(...)` markup, plus the `.ds-icon` rules from `design_system/css/icons.css`. Keep the buttons' accessible names ("Done", "Menu", "More"), update `flow_tests.rs` and `render_tests.rs`, and put before and after screenshots in the PR.
