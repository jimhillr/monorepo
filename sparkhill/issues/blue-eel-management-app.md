---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-06
---

Jim, 2026-12-06: "Do we have an admin app for blue eel yet so that we can do much of this lettering feedback on with visibility from domain experts." Not yet. Plan Blue Eel's management app (decision 0018 in `standards/docs/decisions/`; glossary "management app"), following Cookbook's `cookbook/manage` and `manage_worker`: domain experts sign in, see each letter of each set and lettering version ([blue-eel-lettering-versions](blue-eel-lettering-versions.md)) beside its contact sheet, leave feedback on a letter and version that the others and Jim can see, upload labelled tracings instead of mailing files, and turn the expert modes on per learner (moving them off the device, `webapp/src/modes.rs`). Learners stay signed out and nothing they draw is sent (SPRK-006): only experts' own feedback and the tracings they choose to upload are stored. Start with a plan in `docs/plans/` (vendors, sign-in, storage, cost now, at 5x and 100x) for Jim to approve before any build.

Plan written, waiting for Jim's approval: [2026-12-blue-eel-management-app](../docs/plans/2026-12-blue-eel-management-app.md). Once approved, split it into one issue file per phase and close this one.
