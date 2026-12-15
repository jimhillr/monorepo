---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel management app / Phase 7: daily sync into the repo"
order: 70
added: 2026-12-06
---

A daily job on the job engine ([operate decision 0003](../../operate/docs/decisions/0003-job-engine.md), not a forge workflow or an agent; a `sparkhill/jobs/expert-sync.toml` job file) reads open feedback from Blue Eel's own `jimhillr-blue-eel` database with a read-only D1 token minted just for each run (credential change, Jim's second approval), and opens one PR with one `sparkhill/issues/lettering-feedback-<set>-<letter>.md` per letter quoting notes with no names, skipping notes whose author ticked "Don't copy this to the repo" (`keep_out_of_repo`, in `blue_eel_feedback`). Marks rows taken up when it lands, and done in a version when a letter PR bumps the version and deletes the issue. Uploaded tracings stay in the database and are never copied (Jim, 2026-12-15: "I don't think we need the tracing data in the repo"). Needs the job engine and phase 4. Design section 7 of the [plan](../docs/plans/2026-12-blue-eel-management-app.md).
