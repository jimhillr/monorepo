---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-03
---

Add a security audit check in [security-check.sh](../standards/scripts/security-check.sh) (next to SEC-006) that fails when a deployed Rust project's `.gitignore` lists `Cargo.lock` or lacks a tracked `Cargo.lock` at its workspace root. Currently `sparkhill/blue_eel` deploys via `sparkhill/blue_eel_cloudflare` while `sparkhill/blue_eel/.gitignore` ignores `Cargo.lock`, so commit `sparkhill/blue_eel/Cargo.lock` (and add its Dependabot entry and pinned `dioxus-cli`) alongside the check. Follow-up from [cookbook's 2026-11-29 risk audit](../cookbook/docs/audits/2026-11-29-risk-risk.md).
