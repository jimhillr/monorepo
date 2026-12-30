---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-29
---

Check [PERF-304](../docs/rules.md) for every web app, not only those someone remembers. Today review and each app's own Playwright test enforce it. Add a `first_payload` line to each site in `standards/web.toml`: the route the first view needs and the spec that holds back telemetry and the app, or `none` with a reason (a page with all it needs in its HTML). `mise run //:audit` fails when a site has no line or its spec is gone. Two apps follow the rule now, so the format can fit both: Bear Down and [Blue Eel](../../sparkhill/blue_eel/e2e/first-answer.spec.ts). [pane](../../pane/issues/first-answer-before-the-app.md) is next.
