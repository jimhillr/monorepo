---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-29
---

Blue Eel's signed-in home waits for its app to download and start before it asks our API who is there and what they may see (`/api/me` and the reads after it). Bring it under [PERF-304](../../performance/docs/rules.md): measure the signed-in home on the slow phone first, then ask for the small first answer in one request from a script in the `<head>`, and let visit counts and crash reports wait for it. Copy [Bear Down's first score](../../bear_down/web/public/first-score.js). Never keep a learner's data in the page or the browser to get there. Done when a Playwright test shows the answer with the telemetry routes held back, within 2.5 seconds on the slow phone.
