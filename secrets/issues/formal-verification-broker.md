---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Formal verification / Phase 2: 5% of every risk-critical crate"
order: 60
added: 2026-12-19
---

Bring the secrets broker to its 5% floor ([formal-verification.md](../../standards/docs/formal-verification.md) FV-002): at least 5 of its 84 non-test functions on Kani harnesses in `broker/src/verification.rs`, with the `kani` check-cfg in `broker/Cargo.toml`. Start with the grant decision (FV-003): a session gets a token only with a valid agent key, only for the scopes and repositories it is allowed, and never for longer than an hour, for every clock value. Prove the pure decision functions; the Worker and GitHub calls stay out.
