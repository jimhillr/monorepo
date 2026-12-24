---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Get chores to the 85% line coverage minimum (COV-001, [testing.md](../../standards/docs/testing.md#code-coverage)) and remove its line from [`standards/coverage.toml`](../../standards/coverage.toml), where its floor is 82.88%. On 2026-12-24 it had 17,010 of 20,523 lines covered, so about 435 more lines get it there. The most uncovered lines are in [src/main.rs](../src/main.rs) (372 of 413), [src/creds.rs](../src/creds.rs) (180 of 270), [src/relay.rs](../src/relay.rs) (121 of 311), [src/tools.rs](../src/tools.rs) (108 of 374) and [src/quality/mod.rs](../src/quality/mod.rs) (105 of 434). Run the built binary against a temporary repo, as [tests/repo_checks.rs](../tests/repo_checks.rs) does, and answer the relay from a local pretend server, never the live one. Raise the floor if it goes up but stays under 85%.
