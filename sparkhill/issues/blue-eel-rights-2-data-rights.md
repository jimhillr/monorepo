---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 2: data rights"
order: 20
added: 2026-12-13
---

Build phase 2 of the [learner rights plan](../docs/plans/2026-12-guardian-learner-expert-rights.md), [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 7: the guardian's Data page per learner (everything kept, grants, history), Export as a zip of JSON and SVG drawings built by the management Worker (per learner and per account), correct the nickname and avatar, pause, delete a learner in one `product_db` batch, delete the account (learners shared with a second guardian stay), and a step in the D1 restore runbook that replays deletes from the history before the Worker serves again. E2e tests: a deleted learner's sessions and grants stop working at once. Needs [phase 1](blue-eel-rights-1-adults-and-learners.md). Build the guardian's pages in Blue Eel's guardian mode ([decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 13, `blue_eel/src/guardian_mode.rs`), not the management app. List the Data page as **Data** in the guardian's left bar ([decision 0007](../docs/decisions/0007-views-by-role.md) item 2, `blue_eel/src/actor.rs`); navigation phase 2 left it out because the page wasn't built yet.
