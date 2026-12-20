---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

Move `chores forge mr create|update|comment|status` onto the relay's `/changes` API ([forge decision 0014](../../forge/docs/decisions/0014-app-only-push-through-broker.md)), so it needs no forge token and lands on the forge secret management picked for the branch. Labels, assignees and reviewer requests need new allowlisted calls in `secrets/service/src/changes.rs` first (labels only from a fixed list, never ones that skip checks). Until then `chores creds change` covers status, checks, edits and comments.
