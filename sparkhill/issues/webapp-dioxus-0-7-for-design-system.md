---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Blue Eel's web app (`sparkhill/blue_eel`) is on Dioxus 0.6, and `design_system_dioxus` needs 0.7, so phase 5 (`issues/design-system-phase-5-link-dist.md`) can only copy CSS into it, and its colours are inline `style:` strings that linking CSS won't change (`src/components/practice.rs`, `settings_panel.rs`, `pages/home.rs`). Move the app to Dioxus 0.7.2 like pane, cookbook and cahokia, then use `Stylesheets` and `ThemePicker` and move the inline styles into a CSS file on tokens. 0.7 also starts the app from a script file, so `blue_eel_cloudflare/_headers` can drop `script-src 'unsafe-inline'`, as its own comment says. Do it as one or two PRs before phase 5's sparkhill/blue_eel step. Report: [libraries pattern-drift](../../design_system/docs/audits/2026-11-29-libraries-pattern-drift.md).
