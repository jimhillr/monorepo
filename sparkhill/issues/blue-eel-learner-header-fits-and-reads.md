---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-28
---

Make the header a learner sees fit a phone and pass contrast. (1) A long nickname pushes the header off the screen, so the practice page slides sideways under the learner's finger: with "Christopher" the page is 388 px wide on 320, 360 and 375 px screens, and nicknames may have 24 letters. Let the chip shrink and cut the name with an ellipsis; its `max-width: 40vw` ignores the time left and the Grown-up button beside it. (2) The time left is white on #178CA4, 3.9 to 1, where WCAG 1.4.3 (AA) asks for 4.5 at that size. Both rules are in [app.css](../blue_eel/public/assets/app.css) (`.session-time`, `.actor-chip`, `.actor-name`). Add a running session with a long nickname at 360 px to [axe.spec.ts](../blue_eel/e2e/axe.spec.ts) and to a no-sideways-scroll check, since no axe test there scans a learner session. Found by [the live UX audit](../docs/audits/2026-12-28-blueeel-live-ux.md).
