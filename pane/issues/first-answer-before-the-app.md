---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-29
---

Pane's Today page waits for its app to download and start before it asks our API what needs Jim. Bring it under [PERF-304](../../performance/docs/rules.md): measure it on the slow phone first, then ask for the few numbers the first view shows in one request from a script in the `<head>`, with the page's other reads after it. Copy [Bear Down's first score](../../bear_down/web/public/first-score.js). Done when a Playwright test shows those numbers with every other request held back, within 2.5 seconds on the slow phone.
