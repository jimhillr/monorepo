---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-09
---

Raise design_system's line coverage from 60.57% (1,115 of 2,828 lines uncovered, nightly run of 2026-12-08) to the 80% minimum (COV-001, [testing.md](../../standards/docs/testing.md#code-coverage)), then remove its line from [`standards/coverage.toml`](../../standards/coverage.toml). Run `bash ../standards/scripts/coverage.sh run` and `cargo llvm-cov --open` to find the uncovered files. Biggest repo-wide gap after the 2026-12-09 coverage push (Jim, 2026-12-09: "up the code coverage requirement to 80% and then try to achieve it").
