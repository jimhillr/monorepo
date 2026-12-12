---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

Port the inline gh and jq script of ../../.github/workflows/all-prune-actions-storage.yml (superseded and idle cache pruning, old smoke-* artifacts) and of pull-request-closed-cleanup.yml into one `chores forge caches prune` command with unit tests, as planned in ../docs/plans/inventory.md, so the rules are tested Rust and the same command can prune another forge's CI storage.
