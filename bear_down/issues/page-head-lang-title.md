---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

The page's HTML has no `lang` (axe `html-has-lang`, serious, on every page load), its title is the crate name `bear_down`, and it has no meta description or Open Graph tags (WEB-101, WEB-102, WEB-108 in [web.md](../../standards/docs/web.md)). Set `lang="en"`, a title such as "Bear Down: which NFL games to root for this week", a description and `og:` tags through a custom `index.html` (or `Dioxus.toml`), and add an axe check to the Playwright tests so it can't come back. Found by the [live-ux audit](../docs/audits/2026-11-29-bear_down-live-ux.md).
