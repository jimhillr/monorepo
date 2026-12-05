---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Merge gate roadmap / Phase 2: approve once, see the line"
order: 30
added: 2026-12-05
---

From the [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md) ("Stops, pauses and break-glass"). The merge gate can only stop by accident. Add a pause a person sets and clears on purpose, with a reason, through the same reviewed control as [forge-gate-clear-stop](forge-gate-clear-stop.md): while paused nothing lands except changes Jim marked front ([forge-gate-front-of-line](forge-gate-front-of-line.md)), like bors's `treeclosed=<priority>`. The pause shows in `/v1/coordinator` and on held changes, and writes an audit record.

Done when a drill pauses and resumes landings in a sandbox with no deploy.
