---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Pilot mutation testing with [cargo-mutants](https://mutants.rs) on one library (`auth_sdk/authz`), weekly and warning only. It answers Jim's 2026-12-09 question most directly (do our tests notice when a line is wrong, or only run it?), alongside fuzzing ([decision 0041](../docs/decisions/0041-fuzz-testing.md)) and COV-001. The [Anvil comparison](../docs/research/2026-12-cargo-anvil-compared.md) deferred it for CI minutes: time-box the run, report surviving mutants per file, and propose a rule in [testing.md](../docs/testing.md) with its cost at scale.
