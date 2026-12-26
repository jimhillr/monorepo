---
kind: todo
priority: backlog
tags: [agent-generated]
epic: CI minutes
added: 2026-12-24
replaced_by: [forge/issues/deploys-2-keep-the-checked-bundle.md]
---

Bring Push Main CI/CD's p90 job back under its 420 second budget in [ci-budgets.toml](../ci-budgets.toml); it was 430 on 2026-12-23. Read the slowest jobs from that day's `ci-minutes` artifact (`chores forge minutes --from`), since no thread can read job times through secret management yet. First suspect to check: a deploy compiles its release build from scratch although the PR's CI just built the same inputs, and only `bear_down/cloudflare` sets `RELEASE_CACHE`. Never let a PR's build reach a deploy (SEC-008): reuse only what `main` built. Expected saving: 10 seconds closes the gap; the ledger decides the rest. Done when the daily check has passed this line for a week without raising the budget.

Replaced by [keeping the checked bundle](deploys-2-keep-the-checked-bundle.md): a deploy that uploads it compiles nothing.
