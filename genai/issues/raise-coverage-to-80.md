---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-09
---

Raise genai's line coverage from 68.51% (507 of 1,610 lines uncovered, nightly run of 2026-12-08) to the 80% minimum (COV-001, [testing.md](../../standards/docs/testing.md#code-coverage)), then remove its line from [`standards/coverage.toml`](../../standards/coverage.toml). Run `bash ../standards/scripts/coverage.sh run` and `cargo llvm-cov --open` to find the uncovered files.
