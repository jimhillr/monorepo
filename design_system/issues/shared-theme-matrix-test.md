---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The plan's "Checking the real pages" step (`design_system/docs/plans/2026-11-design-system.md`) gives each Dioxus web app a Playwright test of all 20 combinations with axe. cookbook and cahokia each have their own copy (`web/tests/design-system.spec.ts`, 87 lines, already drifting: one test per page in cahokia, one per combination in cookbook), and pane and bear_down have none. Ship one helper in design_system (for example `design_system/js/theme-matrix.ts`, reading `dist/tokens.json` and an app's `design/theme.toml` so bear_down's Bears theme is included), move cookbook and cahokia to it, and add it to pane/web and bear_down/web. Done when four apps call the same helper and none keeps its own loop. Report: [libraries pattern-drift](../docs/audits/2026-11-29-libraries-pattern-drift.md).
