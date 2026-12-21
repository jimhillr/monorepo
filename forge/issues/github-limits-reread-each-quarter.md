---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 160
added: 2026-12-20
---

GitHub's secondary limits "are subject to change without notice", so [GitHub's documented limits](../docs/research/2026-12-github-limits.md) goes stale. Make the re-read a deterministic job, not an agent's memory: a `chores forge limits-check` command that reads the pinned commit of [`github/docs`](https://github.com/github/docs) named in `forge/github-limits.toml`, fetches the same files at the newest commit, and fails with a diff when a sentence our budgets quote has changed (the quoted sentences are stored beside each entry). Run it every quarter from the job engine, and by hand after any limit answer. A failure opens one PR that updates the research, the budgets and the pin. Rule 10 of [forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md).

Cost now, at 5x and at 100x: none.
