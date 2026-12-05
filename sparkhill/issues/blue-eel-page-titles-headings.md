---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Every Blue Eel page has the same title, "Blue Eel", and the description "Learn to read", which is wrong for a writing app and under WEB-101's 70 characters; the practice, congratulations and wrong-page screens have no `h1` (axe `page-has-heading-one`, WEB-204). Give each route its own `document::Title` and `document::Meta` (`Letter practice · Blue Eel`), an `h1` (the card's title can be one), a real description of the app in the page and manifest, an accessible name for the ✓ button ("Done") and a label for the canvas ("Writing area"). Found by the blueeel live-ux audit: [report](../docs/audits/2026-11-29-blueeel-live-ux.md).
