---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

Every page jumps when the wasm starts: the nine stylesheets (`asset!` in `web/src/main.rs` and `design_system_dioxus::Stylesheets`) are `document::Stylesheet` links that only exist once the app renders, so the browser lays the page out unstyled and again when they arrive. Lighthouse mobile on a local release build measures CLS 0.55 to 1.67 on `/`, `/recipe/100` and `/plan/1` (WEB-303 allows 0.1; the home page was 0 on 2026-11-29), with `<body>` as the shifted node. Build the CSS with `AssetOptions::css().with_static_head(true)` so `dx bundle` writes the links into `index.html`'s head, as `bear_down/web/src/main.rs` does, and turn on `design_system_dioxus`'s `static-head` feature in `web/Cargo.toml` so its tokens and base sheets go there too (the built `index.html` has no stylesheet link today). Tried on a throwaway build: CLS fell to 0 on `/` and 0 to 0.146 on `/recipe/100` and `/plan/1` (the rest is the sidebar, `web-recipe-layout-shift-on-phones.md`) and the score rose from 49-55 to 67-71, with FCP about 0.5 s later because the sheets now block the first paint. Confirm CLS under 0.1 on those three pages once the sidebar fix is in too. This also helps `web-paint-before-wasm.md` and `web-recipe-layout-shift-on-phones.md`. Evidence in the [perf-budget report](../docs/audits/2026-12-19-performance-perf-budget.md).
