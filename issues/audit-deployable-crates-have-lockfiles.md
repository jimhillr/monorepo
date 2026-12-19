---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Add a security check (a `chores` command run by `//:audit`, a new SEC id in `standards/docs/security.md`) that every Rust crate a project deploys or releases has a tracked `Cargo.lock`, either its own or its workspace's, and that no `.gitignore` ignores it. Today `sparkhill/webapp` (Blue Eel, live) and `blueeel` ignore theirs, so SEC-003 and SEC-006, which start from tracked lockfiles, can't see them. Found by the [blueeel risk audit](../sparkhill/docs/audits/2026-12-05-blueeel-risk.md#1-the-live-app-is-built-from-unlocked-dependencies).
