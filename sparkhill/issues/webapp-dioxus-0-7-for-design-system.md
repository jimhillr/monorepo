---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Blue Eel's web app (`sparkhill/blue_eel`) is on Dioxus 0.7.10 since 2026-12-12, and its Content Security Policy no longer allows inline scripts (`blue_eel_cloudflare/_headers`). Left: use `design_system_dioxus`'s `Stylesheets` and `ThemePicker` in place of the compiled-in design system CSS (`src/look.rs`), and move the pages' inline `style:` colors (`src/components/practice.rs`, `settings_panel.rs`, `pages/home.rs`) into a CSS file on `--ds-` tokens. That is the sparkhill/blue_eel step of design system phase 5 (`issues/design-system-phase-5-link-dist.md`), and it changes what learners see, so do it with [blue-eel-design-system-default](blue-eel-design-system-default.md), once the domain expert approves the look. Report: [libraries pattern-drift](../../design_system/docs/audits/2026-11-29-libraries-pattern-drift.md).
