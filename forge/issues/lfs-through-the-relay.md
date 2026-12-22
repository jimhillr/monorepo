---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Big files in LFS (forge decision 0021)"
order: 30
added: 2026-12-22
---

Agents push only through the relay, so it must carry LFS ([forge decision 0021](../docs/decisions/0021-big-files-in-lfs-on-our-own-store.md) point 4). Serve the batch API on the relay's own path with the same agent-key check it does for git, backed by the same `forge/lfs` library and bucket (service binding to the LFS Worker, or the binding directly). Then `chores creds push` ([relay.rs](../../chores/src/relay.rs)) sets `lfs.url` to that path and drops `GIT_LFS_SKIP_PUSH=1`. Delete [secrets/issues/relay-lfs.md](../../secrets/issues/relay-lfs.md) and the comment pointing at it in relay.rs in the same PR; this replaces it (it proposed relaying to each forge's LFS). Done when an agent sandbox pushes a branch with a new 5 MB LFS file and a fresh clone with the store's `lfs.url` fetches it.
