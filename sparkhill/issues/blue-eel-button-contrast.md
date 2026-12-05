---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Blue Eel's text fails WCAG AA contrast (axe `color-contrast`, serious, on every page): white on the #18B7BE buttons (Begin, Start, I'm Ready to Try, ✓, Go, Save) is 2.45:1, the practice card's white title on #178CA4 is 3.94:1 and its #e8f4f6 subtitle 3.51:1, against 4.5:1 needed. The colours come from the live app, so pick darker shades of the same teal (or dark text on the light teal) that keep the look and reach 4.5:1, and add an axe check so it stays fixed. Found by the blueeel live-ux audit: [report](../docs/audits/2026-11-29-blueeel-live-ux.md).
