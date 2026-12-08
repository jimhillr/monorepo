---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`blue_eel_cloudflare/_headers` sets no `Cache-Control` (WEB-305): the hashed wasm (265 KB compressed) and JavaScript should be `public, max-age=31536000, immutable` under `/assets/*`, and HTML revalidated with `max-age=0, must-revalidate`, so a returning learner on a slow connection doesn't wait for the wasm again. Add the rules and a config test in `tests/config.rs`. Found by the blueeel live-ux audit: [report](../docs/audits/2026-11-29-blueeel-live-ux.md).
