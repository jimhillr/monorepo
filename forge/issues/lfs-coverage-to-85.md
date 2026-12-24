---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Get [forge/lfs](../lfs/README.md) to the 85% line coverage minimum (COV-001, [testing.md](../../standards/docs/testing.md#code-coverage)), so the Nightly coverage run doesn't fail on it. It is newer than the last run of 2026-12-20, and measured by hand on 2026-12-24 it was 73.66% (551 of 748 lines), under the old 80% minimum too, so it has no floor in [`standards/coverage.toml`](../../standards/coverage.toml). 167 of the 197 uncovered lines are the S3 backend, [lfs/src/s3/mod.rs](../lfs/src/s3/mod.rs), which only the `test:garage` task runs: test it against a pretend S3 answer in the ordinary tests. About 85 more lines get it there.
