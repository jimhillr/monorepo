---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Forge decision [0001](../docs/decisions/0001-provider-agnostic-processes.md) point 8 guarantees that `forge conformance --host <name>` runs "weekly and after every gate or CI change", and a host that fails can't be primary. The suite exists (`forge/src/cases.rs`, `forge/conformance/`), but no workflow or scheduled job runs it: no file in `.github/workflows/` names it, and the gate went live on 2026-12-01 and changed several times since without a run. Add a weekly run and a run on changes to `forge/merger/**`, `forge/gate/**` and `forge/ci/**`, writing its report where the evals store results, and list it in the repo's inventory of scheduled processes (Jim, 2026-12-01: no hidden crons). See the [audit report](../docs/audits/2026-12-05-operate-decision-drift.md).
