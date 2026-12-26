---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-26
---

From 2027-01-22, delete the `sharing-no-device-routes-live` eval from [evals.toml](../evals.toml). It checks that `/api/learner/grants`, the device-keyed sharing route retired on 2026-12-22, answers 404 on the live Worker; by then the route has been gone a month. `sharing-stays-shut-live` keeps watching the sharing route in use, `/api/grants`.
