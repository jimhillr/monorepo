---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 130
added: 2026-12-20
---

GitHub budgets live in four places and none says which GitHub limit it protects ([callers audit](../docs/research/2026-12-github-callers.md) gap 10): `[budgets]` in [`standards/reviewers.toml`](../../standards/reviewers.toml), the relay's [`wrangler.toml`](../../secrets/service/wrangler.toml), constants in the Workers, and [relay-per-caller-budgets](relay-per-caller-budgets.md).

Add `forge/github-limits.toml`: one entry for each row of the budgets table in [forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md), with GitHub's number, our budget, `kind` (`documented` or `inferred`), the docs URL and the date it was last read. The gate, the relay and `chores forge` take their numbers from it at build time, and a test fails when a budget is above GitHub's number or an entry has no source. `standards/reviewers.toml` keeps Jim's own caps (threads, pull requests a day) and points here for the rest. Rule 1.

Cost now, at 5x and at 100x: none.
