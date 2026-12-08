---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Stacked pull requests
order: 30
added: 2026-12-08
---

A stack is found by open heads in the upper change's history ([decision 0011](../docs/decisions/0011-stacked-pull-requests.md), Downsides). If a lower PR is pushed again and the upper branch is not merged forward, the old lower head is no longer open, so the upper change lands with the lower change's old commits ahead of it. Also hold an upper change when an open PR's branch name matches a branch whose old head is in its history (the coordinator already records each PR's branch in `Seen.branch`), with a test in `forge/merger/src/stack.rs`.
