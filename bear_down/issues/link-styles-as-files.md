---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

bear_down still inlines its CSS: `web/src/main.rs` passes its Bears theme as `app_css: Some(include_str!(...))` and its own sheet as `style { {STYLE} }`, which is why `web/public/_headers` still allows `style-src 'unsafe-inline'`. cookbook and cahokia moved to linked files and dropped it. Load `design/theme.css` with `app_stylesheet` and `style.css` with `document::Stylesheet`, both as `asset!` files, add `data-theme="bears"` and `data-ds-default="bears"` to an `index.html` like cookbook's, and remove `'unsafe-inline'` from `style-src`. Done when the CSP test (or a new one) passes without it. See the design_system README, "Using it". Report: [libraries pattern-drift](../../design_system/docs/audits/2026-11-29-libraries-pattern-drift.md).
