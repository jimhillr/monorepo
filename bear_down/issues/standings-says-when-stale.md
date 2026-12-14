---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-14
---

Make the `/standings` page flag itself when it is behind (rule 1 of [decision 0018](../docs/decisions/0018-what-a-fan-needs-beyond-the-guide.md)): today it states which games it includes, when it was built and the next kickoff, and leaves the fan to compare. Add a `stale_after` time (next kickoff plus about four hours) and show a "not updated since" note once it passes, keeping the page readable with JavaScript off (a same-origin script, as the CSP allows only `'self'`). Done when a Playwright test with a fixed clock sees the note appear.
