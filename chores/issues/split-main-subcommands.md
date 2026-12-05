---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-01
---

Split `chores/src/main.rs` (711 lines) so each subcommand registers in its own module, and `main.rs` holds no list every new command edits. Every command added today touches the same `Command` enum and `match`, so parallel PRs collide there: the gate refused a landing on 2026-12-01 because a branch and main both changed this file. Follows the small-files rule in AGENTS.md (Jim, 2026-12-01).
