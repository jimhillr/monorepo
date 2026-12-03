---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`web/public/_headers` sets no `Cache-Control`, so the hashed `/assets/*-dxh*.wasm` and `.js` aren't cached as immutable and the HTML isn't marked must-revalidate (WEB-305 in [web.md](../../standards/docs/web.md)). Add `/assets/*` with `Cache-Control: public, max-age=31536000, immutable`, and `/`, `/index.html` and `/rooting.json` with `public, max-age=0, must-revalidate` (the nightly rebuild must show at once). Found by the [live-ux audit](../docs/audits/2026-11-29-bear_down-live-ux.md).
