---
kind: todo
priority: backlog
tags: [agent-generated]
epic: forge / No Python
order: 20
added: 2026-11-29
---

The merger Worker (forge/merger) now checks each approved MR with the Rust gate rules (forge/ci/gate as a path dependency with default-features = false, standards/reviewers.toml from main) before it starts the CI gate job or merges, and handles a pipeline with no gate job. What is left: one bootstrap paste (forge/ci/gitlab/bootstrap.yml without the jimhillr-gate job, prepared and tested before asking Jim), then delete forge/ci/gate.py and forge/ci/test_gate.py with their lines in standards/python-files.toml (QUAL-408), and point the docs that name gate.py at forge/ci/gate.
