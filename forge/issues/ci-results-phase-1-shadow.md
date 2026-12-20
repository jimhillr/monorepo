---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Run CI once"
order: 10
added: 2026-12-20
---

Build the CI results API in shadow mode ([plan](../docs/plans/2026-12-run-ci-once.md), [decision 0016](../docs/decisions/0016-signed-ci-results.md)). A forge Worker with D1 and R2 takes per-check results as in-toto Statements, verifies GitHub Actions and GitLab CI OIDC tokens (issuer, repository, sha, workflow ref and sha from main, runner environment), stores logs by digest with 30-day retention, and countersigns each record (Ed25519 and ML-DSA-65). Forge runners post their results beside `CI result`. The gate reads them and logs, per change, whether it would have agreed with `CI result`; it changes no landing. Done when a week of shadow data shows agreement rate, top-up needs and how many changes avoid protected paths.
