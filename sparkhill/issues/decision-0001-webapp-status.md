---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Decision 0001's Consequences say "The webapp is still not deployed" and point to `issues/pages-deploys-smoke-playwright-tests-blueeel.md`, which is about the top-level `blueeel` stub, not Blue Eel. Blue Eel has deployed from `blue_eel_cloudflare` to its own Pages project, `jimhillr-sparkhill-webapp`, since 2026-11-27, and `blue_eel_cloudflare/README.md` cites 0001 for that though 0001 only decides the website. Add a dated status line to 0001 saying where the webapp went, or record the webapp's Pages project (and the later move to a Worker in decision 0020) as sparkhill decision 0002, and point the README at it. Found by the [docs-truth audit](../docs/audits/2026-11-29-docs-docs-truth.md).
