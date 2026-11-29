---
added: 2026-11-29
kind: todo
priority: backlog
tags: [agent-generated]
epic: "forge / Phase 1"
---

# Phase 1: `chores forge ci-lint` for GitLab CI changes

A change to `forge/ci/gitlab/checks.yml` can't test itself in its own MR pipeline (decision 0004), so agents lint it first. Today that is the manual API call in `forge/ci/README.md`. Make it a `chores forge ci-lint` command (scripts stay Rust-only, QUAL-404): post the bootstrap with its child pipeline pointed at the branch, and `checks.yml` on its own, to GitLab's CI lint API, and fail on any error.

`forge/ci/gate.py` is Python because it runs in the gate job with no toolchain. Port it to a static `chores` binary too, published as a pinned release asset, once `chores forge` has a release.
