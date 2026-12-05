---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

The page has two controls for light and dark that don't agree: the masthead's `SchemeToggle` (☾ Dark / ☀ Light) and the Appearance footer's **Colours** select from `design_system_dioxus`'s `ThemePicker`. Walked on a release build of `main`: after pressing ☾ Dark the page is dark but **Colours** still says "Match system"; choosing **Colours: Light** then makes the page light while the masthead button still offers "☀ Light". Keep one source of truth: have the toggle and the select read and write the same setting (the design system's scheme store), or drop the footer's Colours select on this app, and add a Playwright test that switches each and checks the other. Found by the bear_down actor's live-ux audit: [report](../docs/audits/2026-12-05-bear_down-live-ux.md).
