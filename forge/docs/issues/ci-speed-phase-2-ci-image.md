---
kind: todo
priority: priority
tags: [agent-generated]
epic: "CI speed (decision 0006) / Phase 2: CI image"
order: 20
added: 2026-11-29
---

Build the `jimhillr-ci` image (Ubuntu 24.04, pinned mise and its tools, stable Rust with clippy and rustfmt, the pinned tools on PATH) in each forge's jimhillr-tools project, pin its digest in tools.lock, and switch every job in forge/ci/gitlab/checks.yml to it: no apt-get, mise installer or rustup in any job, and the audit's .cache upload and download go away (about 50 s per audit job, measured on !74 and !63).
