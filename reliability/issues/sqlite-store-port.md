---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

Row 4 of the [vendor register](../docs/vendors.md) names `luggage` as the port for service data, but luggage is on hold and the two D1 users, tofu_state and forge/gate, call the workers-rs D1 binding directly. Their SQL is plain SQLite and their migrations are plain numbered files ([decision 0038](../../standards/docs/decisions/0038-database-migrations.md)), so what ties them to D1 is only the access code: `env.d1()`, `prepare/bind`, and `batch` in place of transactions.

Design a small SQLite store trait (query, execute, batch) that stands on its own now: a D1 adapter, a libSQL adapter over HTTP for the SaaS B seat (Turso, or a self-hosted `sqld`) and a rusqlite adapter for tests and the self-hosted seat. It is only a storage layer: it moves rows between our code and a SQLite vendor and makes no privacy promise.

Luggage is a different and much larger thing. Jim (2026-12-07): it "wraps/encrypts everything at the source and only the user can unwrap it", with user-granted field-level permissions and enforced deletion after use, so "it has an incredibly high bar for execution. These small wrappers at the store level might only be a tiny piece of that ecosystem." So keep this trait free of anything luggage-shaped, and only note in the decision that it could later be one low-level backend under luggage. Row 4's port should say what holds today (this trait for SQLite service data) and that luggage is the long-term layer for end-user data.

Price each seat now, at 5x and 100x; update row 4 and its notes; record it as a reliability decision for Jim.
