---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Take `'unsafe-eval'` out of Blue Eel's Content Security Policy (`script-src` in [_headers](../blue_eel_cloudflare/_headers), threat SPK-T15 in [threat.toml](../docs/threat.toml)). Dioxus 0.7's `document::eval` runs its JavaScript with `new Function()`, and Blue Eel builds about 70 calls from strings (the canvas in `blue_eel/src/canvas_js.rs`, the modes, the saved progress, the learner session, the look). Move that JavaScript into files loaded with `#[wasm_bindgen(module = ...)]` (served from Blue Eel's own origin, so `'self'` covers them) and call them with typed arguments, or use `web-sys` directly where it is only `localStorage` or focus, one module per PR, until no `eval(` is left; then drop `'unsafe-eval'` and let [e2e/csp.ts](../blue_eel/e2e/csp.ts) prove nothing breaks. This also makes the experts' lazy bundle ([blue-eel-experts-lazy-bundle.md](blue-eel-experts-lazy-bundle.md)) a size question only. After it, the `style=""` attributes Dioxus sets (`style-src-attr 'unsafe-inline'`) can move to classes in `blue_eel/public/assets/app.css` the same way.
