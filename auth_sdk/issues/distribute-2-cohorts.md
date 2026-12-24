---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 120
added: 2026-12-24
---

Distribute, part 2 of [deploy decision 0004](../../deploy/docs/decisions/0004-deploy-deliver-distribute.md), item 14. Add the `cohort` stage to the flags library: a flag can be on for everyone holding a level the app declares in `levels.toml` (experts, guardians, educators), and for people who opted in to early features on their own account page. Resolution order stays fail-closed: persona, the person's own setting, cohort, the state for everyone, the code default. The Flags page offers the app's cohorts by name, and each change is a history row. Personas must be able to stand in a cohort so tests cover it. Done when Blue Eel can turn a flag on for all experts without listing them.
