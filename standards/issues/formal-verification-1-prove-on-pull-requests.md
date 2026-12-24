---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Formal verification / Phase 1: measure and run"
order: 12
added: 2026-12-24
---

Prove a risk-critical crate on every pull request that changes it (FV-006, [formal-verification.md](../docs/formal-verification.md)). Today [Weekly verification](../../.github/workflows/weekly-verification.yml) runs on a pull request only when it changes a proof, a `docs/verification.toml` or the check itself, so a change that breaks a proven function shows up on the next weekly run. Add `chores verify run --base <ref>`, which proves only the listed crates the change affects (their own files and the path dependencies `affected.sh` follows), and run it as its own job in pull request CI with Kani cached, inside the CI-1xx budgets ([ci.md](../docs/ci.md)). Installing Kani takes several minutes uncached, so the job must skip the install when no listed crate changed. Then drop the workflow's own `pull_request` trigger. Done when FV-006 shows In force.
