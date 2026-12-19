---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Private GitHub / Phase 2: cheaper CI"
order: 30
added: 2026-12-17
---

Bake a single pinned CI container image (Ubuntu 24.04 with build-essential, pkg-config, libssl-dev, git, mise, Rust + wasm32-unknown-unknown, and prebuilt chores/cost/risk/evals binaries) hosted on GitLab Container Registry / GHCR so GitLab checks.yml, GitHub Actions, and local hooks share one environment with zero per-job apt-get or mise/rustup downloads. Eliminates Ubuntu mirror sync flakes and guarantees identical checks across forges.
