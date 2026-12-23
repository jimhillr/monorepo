---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Once [PR 1997](https://github.com/jimhillr/monorepo/pull/1997) has landed, remove the unused `chacha20` dependency from [`blue_eel_manage_worker/Cargo.toml`](../blue_eel_manage_worker/Cargo.toml) and its `Cargo.lock`. It sealed Blue Eel's consent forms until 2026-12-23 and was left in only because removing it conflicts with that PR's `Cargo.lock`.

Done: `chacha20` is no longer a direct dependency of `blue_eel_manage_worker`, and `mise run ci` passes there.
