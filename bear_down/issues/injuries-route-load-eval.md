---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Add a load eval for `GET /api/injuries`, `GET /api/standings` and `GET /api/results` on [the live Worker](../live/README.md) (PERF-101). The local run's site address is the Worker's own since 2026-12-24 ([pull request 2122](https://github.com/jimhillr/monorepo/pull/2122)), so the routes reach the `Injuries` and `Oddsmaker` Durable Objects. They answer `204` with nothing kept; seed a kept page if the lab can, so the eval times a real answer of about 45 KB. $0: it runs on the CI runner.
