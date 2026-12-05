---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Decision 0019 says there is "one decision function, several readers": `chores gate` reads `standards/reviewers.toml` and becomes the `Review roles` check, and nothing else keeps its own list. Today the reviewers file is read by `forge/ci/gate.py` (Python, forge decision 0004) on GitLab, while `chores gate` still implements the old `human-review` label (PR-004) from hard-coded tags, and the forge gate Worker is a third reader to come. Python also breaks QUAL-404 (scripts stay Rust-only) unless forge 0004 records the exception. Decide which reader is the one decision function (likely a Rust crate the gate Worker and `chores gate` share, with gate.py as its frozen bootstrap stand-in), record it as a dated amendment to 0019, and file the port as an issue in `forge`. The tier-to-plane rename is already tracked in `issues/planes-rename.md`. See the [decision drift report](../docs/audits/2026-11-29-decisions-decision-drift.md).
