---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

On a 320 px phone the guide's footer line wraps and "How it works" (79 by 19 px) is too short and too close to its neighbors: axe `target-size`, WCAG 2.2 AA 2.5.8, serious, and the only axe failure on the site ([audit 2026-12-23](../docs/audits/2026-12-23-bear_down-live-ux.md), finding 6). Give the link in `.footer-line` (`web/src/style.css`) at least 24 px of height, and scan the whole home page at 320 px with the `wcag22aa` tag in the browser tests, which use that tag only for the consent banner today.
