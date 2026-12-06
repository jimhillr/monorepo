---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-06
---

On a 390px phone the masthead takes three rows (brand, team picker, then star, TV market, help, dark and sponsor), about 160px of a 844px screen, though `web/src/style.css` says it keeps to two; and the goal toggle wraps "NFC North" onto a second line. Seen in the screenshots of the responsive layout PR (2026-12-06). Fit the masthead in two rows on a phone (for example a shorter team picker label, or moving the scheme toggle into the footer menu) and keep the goal toggle on one line (smaller type or a scrolling segmented control), with a Playwright check at 390px.
