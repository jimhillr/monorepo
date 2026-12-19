---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Blue Eel's CSP allows `script-src 'unsafe-eval'` (and `'unsafe-inline'`, which [webapp-dioxus-0-7-for-design-system](../../issues/webapp-dioxus-0-7-for-design-system.md) removes), because the app drives the canvas and `localStorage` by sending JavaScript source to `document::eval` about 20 times (`src/components/practice.rs`, `settings_panel.rs`, `settings.rs`, `progress.rs`, `canvas_js.rs`). Today every value spliced into that source is quoted with `serde_json` and tested (`keys_are_quoted_safely_in_javascript`, the settings test with `alert(1)`), but with eval allowed one missed quote becomes script injection on a children's app. Move the canvas code into a same-origin script file and call it, and `localStorage`, through `web-sys`/`js-sys` bindings instead of code strings, then drop `'unsafe-eval'` from `webapp_cloudflare/_headers` and the CSP test. Found by the [risk audit](../../docs/audits/2026-12-05-blueeel-risk.md#2-the-csp-allows-eval-because-the-app-runs-on-it).
