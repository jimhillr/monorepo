---
kind: todo
priority: priority
tags: [agent-generated]
epic: "CI speed (decision 0006) / Phase 3: lock-keyed caches"
order: 30
added: 2026-11-29
---

Key each project ci job's cache on the project, its Cargo.lock hash and the toolchain (GitLab cache:key:files plus prefix) so dependencies compile only when the lock or toolchain changes (decision 0006 point 8). Measure job-minutes per MR before and after and record them in forge/docs/cost.toml.
