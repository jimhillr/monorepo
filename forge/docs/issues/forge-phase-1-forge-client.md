---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "forge / Phase 1"
order: 10
---

# Phase 1: one `chores forge` client for host API calls

The client itself is built: `chores/src/forge/` has the GitHub and GitLab adapters, the token lookup (`chores creds token <host>`, then the environment) and the write budgets with the stop on rate-limit answers, and `chores forge mr create/update/comment/status` and `chores forge budget` use it. What's left is moving the other callers onto it.

The inventory found 13 scripts and 6 crates that call the GitHub API or read `GITHUB_*` directly. Move them all behind one client with an adapter per host (GitHub, GitLab, Forgejo):
- `chores forge label`, `prs` (a list beside `mr status`), `branches`, `caches prune`, `release` and `usage`;
- callers: `resources.sh`, `downloads.sh`, `evals.sh`, `free-tiers.sh`, `billing-check.sh`, `infra/scripts/env-gate.sh`, the label steps in `pull-request-ci.yml`, `pull-request-human-review.yml` and `infra-plan.yml`, and pane's `queue.rs` and `acks.rs`.

Each new command goes through `forge::client::Client::call`, so it gets the write budgets (150 writes an hour, and a stop on any rate-limit response) for free. See [inventory section 5](../plans/inventory.md#5-code-that-calls-the-host).
