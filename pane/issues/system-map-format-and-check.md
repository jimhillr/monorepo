---
kind: todo
priority: priority
tags: [agent-generated]
epic: "System map / Phase 1: the map"
order: 10
added: 2026-12-23
---

Add the `<project>/docs/system.toml` format from [pane decision 0005](../docs/decisions/0005-system-map.md) as serde types in `pane_model`, and `chores system-map check` with SYS-001 to SYS-005, run by the audit. A project with no file passes. Read parts from the same `wrangler.toml`, `infra` and `standards/resources.toml` reader the Resources page uses ([resources.rs](../snapshot/src/resources.rs)), adding Containers and service bindings, which it skips today. Document the format and the rules in [system-diagrams.md](../../standards/docs/system-diagrams.md). Done when each rule has a test that fails and one that passes.
