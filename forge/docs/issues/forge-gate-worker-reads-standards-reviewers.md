---
kind: todo
priority: backlog
added: 2026-11-29
tags: [agent-generated]
epic: "forge / Phase 2"
---

# Gate Worker reads standards/reviewers.toml

The local gate Worker (`forge/gate`) still reads its own `forge/reviewers.toml`, with path rules and one reviewer list. The GitLab CI gate (`forge/ci/gate.py`, decision 0004) reads `standards/reviewers.toml`, decision 0019's domain x plane matrix. Move the Worker to the same file and the same per-cell rule, then delete `forge/reviewers.toml`, so the two gates can't disagree about who must approve.

Done when `forge/reviewers.toml` is gone and `cargo test` in `forge/gate` checks the Worker against `standards/reviewers.toml`.
