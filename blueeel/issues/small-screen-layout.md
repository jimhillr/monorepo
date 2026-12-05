---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Fix `blueeel`'s layout on small phones. Rendered with `dioxus-ssr` and walked with Playwright (screenshots in the audit folder in the inbox): at 320 px the Lessons pill in the header is cut off, and the lesson cards (`grid-template-columns: repeat(auto-fit, minmax(250px, 1fr))` inside 40 px section padding) run past their section's right edge; h2 headings are 40 to 48 px on a 390 px iPhone. axe-core 4.10 also flags no `main` landmark and three sections outside any landmark (wrap the sections in `main`). Use `clamp()` for heading sizes, `minmax(min(250px, 100%), 1fr)` for the grid and let the nav wrap; check at 320, 375 and 1280 px (`standards/docs/web.md`). Only worth doing if `decide-blueeel-future.md` keeps the project. [report](../docs/audits/2026-11-29-blueeel-requirements-reality.md).
