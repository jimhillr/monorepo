---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

Without the claude.ai GitHub connection, threads can't watch their own PRs. The relay's `/changes` ([forge decision 0015](../docs/decisions/0015-relay-in-forge.md), phase 2) already reads a change's state, draft flag and head (`GET /changes/<branch>`) and its head's checks (`GET /changes/<branch>/checks`), but not reviews, and it can't tell a landed change from a closed one: the gate lands by writing main, so the forge shows the PR closed, not merged. Add read-only routes, still limited to `claude/*` branches: `GET /changes/<branch>/reviews` (each review's state, the commit it was on and the reviewer's login, never its body text beyond 500 characters) and a `landed` field on `GET /changes/<branch>` (the main commit whose `Merge-request:` trailer names this change, from the gate's trailers). Then `chores creds change status` prints state, checks, reviews and landed in one call. Build it in `forge/relay`, not in secret management. $0.
