---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

WEB-108 wants an `og:image` of 1200 by 630 on every public page, and Bear Down has none, so a shared link shows only words. Draw one card (the name, what it does, no team's or the league's marks), put it in `web/public/`, and name it with its width, height and alt text in `web/index.html` and in `tags()` in [cli/src/head.rs](../cli/src/head.rs), with `twitter:card` as `summary_large_image`. Blue Eel's is an example (`sparkhill/blue_eel/index.html`).
