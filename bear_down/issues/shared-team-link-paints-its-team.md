---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

A shared link such as `/?team=DET` first paints the Bears: the prerendered `index.html` is the Bears' guide, so until the wasm runs (and for good with JavaScript off, or in a link preview that reads the title and Open Graph tags) a Lions fan sees "BEAR DOWN", Bears colors and the Bears' games, then the page swaps. Checked with the wasm blocked on a Pixel 5 (screenshot in the audit's inbox folder). WEB-201 and WEB-306 want the right content in the HTML. Prerender a page per team (`/teams/DET` or `/det`, each with its own title, description, canonical and `og:` tags) and point the team picker and shared links at it, keeping `?team=` as a redirect. Still so on the live site on 2026-12-23. Found by the [2026-12-19 live-ux audit](../docs/audits/2026-12-19-bear_down-live-ux.md).
