---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Add a load eval for `GET /api/injuries` on [the live Worker](../live/README.md) (PERF-101) after [pull request 2122](https://github.com/jimhillr/monorepo/pull/2122) lands. Until then the local run's site address isn't the Worker's own, so the route answers `404` before it reaches the `Injuries` Durable Object and an eval would time nothing. With it, the route answers `204` with nothing kept; seed a kept page if the lab can, so the eval times a real answer of about 45 KB. $0: it runs on the CI runner.
