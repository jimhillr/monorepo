---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Run CI once"
order: 20
added: 2026-12-20
---

Make `chores ci run` produce author results ([plan](../docs/plans/2026-12-run-ci-once.md) phase 2, Jim's refinement). The pinned CLI makes its own clean `git worktree` of the commit, checks the tree id matches and nothing is dirty or ignored, runs every check from the CI definition itself, and records per-check passed, failed or skipped with the reason, command, exit code and log digest. It posts its own version and binary digest plus an environment digest (mise tool versions, `rustc -vV`, OS, image digest) to the results API with the session's short-lived token; the API refuses versions not pinned on main. `hooks.sh` calls it. Done when a sandbox push posts a result the API accepts and the gate logs it in shadow.
