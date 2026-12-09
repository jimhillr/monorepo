---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Measure line coverage on pull requests for each affected Rust project, not only nightly, the way Cargo Anvil's coverage gate does ([comparison](../docs/research/2026-12-cargo-anvil-compared.md)). Keep each project's threshold in the project itself (its `docs/project.toml` or `Cargo.toml` metadata, decision 0022), defaulting to COV-001's 80%, and count only shipped code: test modules, examples and benches excluded. Try the MIT-licensed `cargo-coverage-gate` (reads `cargo-llvm-cov` LCOV, per-package thresholds, removes test-only code) before extending [coverage.sh](../scripts/coverage.sh); add it to the tech radar if adopted. It warns until Jim makes COV-001 an error ([testing.md](../docs/testing.md#code-coverage)), and should share the run with COV-002 ([issue](coverage-ratchet.md)). Measure the extra CI minutes on two projects first and put them in the PR.
