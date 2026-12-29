---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-29
---

Check [PERF-304](../docs/rules.md) for every web app, not only those someone remembers. Today review and each app's own Playwright test enforce it. Add a `first_payload` line to each site in `standards/web.toml`: the route the first view needs and the spec that holds back telemetry and the app, or `none` with a reason (a page with all it needs in its HTML). `mise run //:audit` fails when a site has no line or its spec is gone. Do it once a second app follows the rule ([Blue Eel](../../sparkhill/issues/blue-eel-first-answer-before-the-app.md), [pane](../../pane/issues/first-answer-before-the-app.md)), so the format fits both.
