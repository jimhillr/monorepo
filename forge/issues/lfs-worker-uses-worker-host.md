---
kind: fix
priority: backlog
tags: [agent-generated]
epic: "Big files in LFS (forge decision 0021)"
order: 85
added: 2026-12-23
---

[forge/lfs_worker's glue](../lfs_worker/src/glue.rs) and `forge_lfs::worker_host` ([worker_host.rs](../lfs/src/worker_host.rs)) both map a Worker request to the LFS library and its reply back. They were written at the same time in two PRs. Make the LFS Worker call `worker_host::serve` for everything after its door checks (it may need to pass in the batch body it already read for the read-only check) and delete its own `send` and route match. Done when only `forge/lfs` holds that code and the LFS Worker's tests pass.
