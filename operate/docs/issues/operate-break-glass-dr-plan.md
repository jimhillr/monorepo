---
kind: todo
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-05 auto-merge-bypassed-gate
order: 60
added: 2026-12-05
---

Incident: [2026-12-05 auto-merge bypassed the gate](../incidents/2026-12-05-auto-merge-bypassed-gate.md).

The [break-glass DR plan](../../../reliability/docs/plans/2026-12-break-glass-dr.md) and its five runbooks in reliability/docs/runbooks/ are written (proposed 2026-12-05): the gate stopped, the gate broken with a fix that can't land, a deploy from a commit not on main, rewinding or repairing main, and one forge down.

What is left: Jim accepts the plan (its "Questions for Jim"), and each procedure is walked once in a sandbox drill (operate-quarterly-incident-drill), as the plan's Drills section says. Procedure 4 (repair main) has never been done and goes first.

Done when the plan is accepted and each procedure has been walked once in a sandbox drill.
