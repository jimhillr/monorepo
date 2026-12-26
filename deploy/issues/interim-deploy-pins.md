---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
replaced_by: [deploy/docs/issues/deploy-phase-2-service-live.md]
---

Hand rollbacks don't stick (plan section 1, race 3): Push Main CI/CD run with `project` and `ref` lasts until the next push that changes the project, or Weekly CD at 10:30 UTC Sunday, which redeploys main's tip. Pins only arrive with `jimhillr-deploy` in phase 2 (January 2027), and no phase 0 or 1 issue covers the gap, so for the next two months a rollback is undone within a day without anyone deciding to. Add an interim pin: a committed `deploy/pins.toml` (project, ref, who, why) that the deploy step reads and honors (skip with a summary line), set and cleared by normal changes, and have the user guide say so. Port the check into a `chores` command rather than growing `deploy-check.sh` (QUAL-404). Found by the [operate audit](../docs/audits/2026-11-29-operate-decision-drift.md), finding 4.

Replaced by the pins in [phase 2](../docs/issues/deploy-phase-2-service-live.md); don't build the interim ones.
