---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Incident 2026-12-05 auto-merge-bypassed-gate
order: 40
added: 2026-12-05
---

Incident: [2026-12-05 auto-merge bypassed the gate](../../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md).

[PR #1131](https://github.com/jimhillr/monorepo/pull/1131) added a one-time ADOPT_MAIN var to forge/merger/wrangler.toml, naming #1130's commit 2cb74530, to lift that one stop. After the recovery, remove it (empty it, or drop the code once forge-gate-clear-stop replaces it), so a later hand-written main at that commit can't be adopted silently. Done when ADOPT_MAIN is empty on main and in the deployed merger.
