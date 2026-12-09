---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-09
---

Raise sparkhill/blue_eel (73.82%, 476 of 1,818 lines uncovered) and sparkhill/blue_eel_cloudflare (70.08%, 38 of 127) to the 80% line coverage minimum (COV-001, [testing.md](../../standards/docs/testing.md#code-coverage)), nightly run of 2026-12-08, then remove their lines from [`standards/coverage.toml`](../../standards/coverage.toml). sparkhill/cloudflare has no lines to measure. Run `bash ../../standards/scripts/coverage.sh run` in each and `cargo llvm-cov --open` to find the uncovered files.
