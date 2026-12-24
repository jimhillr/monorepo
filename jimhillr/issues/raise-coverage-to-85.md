---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Get jimhillr to the 85% line coverage minimum (COV-001, [testing.md](../../standards/docs/testing.md#code-coverage)) and remove its line from [`standards/coverage.toml`](../../standards/coverage.toml), where its floor is 82.46%. On 2026-12-24 it had 329 of 399 lines covered, so 11 more lines get it there. The uncovered ones are mostly [model/src/main.rs](../model/src/main.rs) (all 27) and [model/src/project.rs](../model/src/project.rs) (23 of 95): one test that runs the binary would do most of it.
