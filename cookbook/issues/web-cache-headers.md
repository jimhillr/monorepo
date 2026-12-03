---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`web/public/_headers` sets no `Cache-Control`, so the content-hashed files in `/assets/` (the 1.76 MB wasm, JS, CSS, fonts) get Pages' default short cache and every return visit revalidates them; Lighthouse flags `uses-long-cache-ttl` and `cache-insight`. Add `/assets/*` with `Cache-Control: public, max-age=31536000, immutable` and keep HTML at `public, max-age=0, must-revalidate` (WEB-305 in [web.md](../../standards/docs/web.md)), and extend the `_headers` tests in `web/src/main.rs` to cover both. `/posthog.js` has no hash, so it stays short-lived. Evidence in the [web actor report](../docs/audits/2026-11-29-web-live-ux.md).
