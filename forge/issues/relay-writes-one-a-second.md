---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 110
added: 2026-12-20
---

The relay's content budget is hourly only (400), and a push sends its blobs, trees and commits back to back ([`glue_github_push.rs`](../../secrets/service/src/glue_github_push.rs)). Two 60-object pushes in one minute make 120 content calls, over GitHub's 80 a minute, and GitHub asks for "at least one second between each request" when writing a lot ([GitHub's documented limits](../docs/research/2026-12-github-limits.md), [callers audit](../docs/research/2026-12-github-callers.md) gap 6).

Fix, rule 5 of [forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md): send every GitHub write of the agent App through one queue in the budget Durable Object: one in flight, a second between writes, at most 40 content calls a minute and 300 an hour. A push that would wait more than 90 seconds is refused with how long to wait (and the hint that a new branch goes to GitLab). Fewer calls help more than waiting: send a text file's content inside the tree call where GitHub's "create a tree" allows it, so a small push is a tree, a commit and a ref. Check that against GitHub's API description before building it.

Cost now, at 5x and at 100x: none. A 60-object push takes about a minute.
