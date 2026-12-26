---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Remove the unused `chacha20` dependency from [`blue_eel_manage_worker/Cargo.toml`](../blue_eel_manage_worker/Cargo.toml) and its `Cargo.lock`. It sealed Blue Eel's consent forms until 2026-12-23 and was left in only until PR 1997 landed (2026-12-24), so nothing blocks this. Remove the comment above it in `Cargo.toml` too.

Done: `chacha20` is no longer a direct dependency of `blue_eel_manage_worker`, and `mise run ci` passes there.
