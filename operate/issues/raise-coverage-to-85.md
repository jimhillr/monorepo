---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Get [the job engine](../job_engine/README.md) (`operate/job_engine`) to the 85% line coverage minimum (COV-001, [testing.md](../../standards/docs/testing.md#code-coverage)) and remove its line from [`standards/coverage.toml`](../../standards/coverage.toml), where its floor is 83.8%. On 2026-12-24 it had 1,133 of 1,352 lines covered, so 17 more lines get it there. 131 of the uncovered lines are in [job_engine/src/billing.rs](../job_engine/src/billing.rs): test the vendor answers its tests skip, such as errors and replies that can't be read.
