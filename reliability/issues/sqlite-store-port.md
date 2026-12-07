---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

Row 4 of the [vendor register](../docs/vendors.md) names `luggage` as the port for service data, but luggage is on hold (on SurrealDB, Hold in the radar) and the two D1 users, tofu_state and forge/gate, call the workers-rs D1 binding directly. Their SQL is plain SQLite and their migrations are plain numbered files ([decision 0038](../../standards/docs/decisions/0038-database-migrations.md)), so what ties them to D1 is only the access code: `env.d1()`, `prepare/bind`, and `batch` in place of transactions.

Design the SQLite part of luggage, not a rival to it. Jim (2026-12-07): luggage "should be a generic wrapper for all sorts of data stores which I acknowledge has numerous tradeoffs but something we should consider as we evolve all of this." So: a small SQLite store trait (query, execute, batch) with a D1 adapter, a libSQL adapter over HTTP for the SaaS B seat (Turso, or a self-hosted `sqld`) and a rusqlite adapter for tests and the self-hosted seat, shaped as luggage's SQLite backend so it folds into luggage when luggage resumes (luggage stays on hold until then; build it where it can move into luggage unchanged, and say where in the decision). Price each seat now, at 5x and 100x; update row 4 and its notes; record it as a reliability decision for Jim, with the tradeoffs of one wrapper over many kinds of store.
