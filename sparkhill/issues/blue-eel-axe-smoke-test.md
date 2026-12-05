---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Blue Eel's Playwright tests run no accessibility check, though [web.md](../../standards/docs/web.md) (WEB-204) says axe runs in the Playwright tests. Add `@axe-core/playwright` and an `@smoke` test that runs axe on home, each practice level (before and after Start), the menu, the settings panel, congratulations and the wrong page, failing on serious and critical results. Disable only `meta-viewport`, which SPRK-007 chooses on purpose, with a comment saying so. Found by the blueeel live-ux audit: [report](../docs/audits/2026-11-29-blueeel-live-ux.md).
