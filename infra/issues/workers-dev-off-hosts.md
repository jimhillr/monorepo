---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 2: a jimhillr.com host per Worker"
order: 20
added: 2026-12-12
---

Give every live Worker its `<name>.jimhillr.com` host in one PR: `secrets`, `forge-merger`, `forge-reviewer`, `tofu-state`, `pane`, `telemetry`, `sponsor`, `blue-eel-manage` and `cookbook-manage`, each a `Host` with the Worker target in [zones.rs](../src/stacks/zones.rs), claimed in its project's `docs/threat.toml` and `docs/isolation.md` (SUB-006). Needs the Worker target first (`infra/issues/zone-worker-hosts.md`, from PR [#1436](https://github.com/jimhillr/monorepo/pull/1436)). Both addresses work afterwards; no holder changes yet. Table and order in the [plan](../docs/plans/2026-12-workers-dev-off.md).
