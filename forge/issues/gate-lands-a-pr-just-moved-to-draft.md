---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-13
---

The gate landed [PR 1576](https://github.com/jimhillr/monorepo/pull/1576) on 2026-12-13 at 21:32 UTC as 8e3e2e6, about 70 seconds after the agent moved it back to draft at 21:31 UTC (Jim had approved at 21:30, then asked for a rework). The draft check in `forge/merger/src/decide.rs` (`mr.draft`) and the coordinator's draft filter (`forge/merger/src/coord_glue.rs`) read the PR when the lease starts, so a PR that turns draft while its lease runs still lands. Fix: right before writing `main`, re-read the PR on its forge and stop with `Wait("draft")` when it is a draft, closed, or its head moved, and add a test that a PR turned draft after the decision does not land. Moving a PR to draft is how agents and Jim pull a PR back (forge/AGENTS.md), so it must win over an earlier approval.
