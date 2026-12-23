---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Add a `chores` check to the audit for the TIME rules a script can see (decision 0046, [time.md](../../standards/docs/time.md)): TIME-101, a Rust field, constant or argument whose name says it holds an instant (`*_at`, `expires*`, `exp`, `iat`, `nbf`, `*_epoch`, `*timestamp*`) typed `i32`, `u32`, `usize`, `isize` or `f32`; TIME-103, an `as usize` or `as isize` cast on an expression that reads the clock (`now`, `as_millis`, `as_secs`, `Date::now`); TIME-104, a migration column with such a name typed `INT4`, `TIMESTAMP` (MySQL) or Postgres `integer`. Waivers are `// TIME-1xx: why` comments. Done when `mise run //:audit` runs it, it passes on main, and it has tests for each finding. Findings that led to it: [Y2038 audit](../../standards/docs/research/2026-12-y2038-audit.md).
