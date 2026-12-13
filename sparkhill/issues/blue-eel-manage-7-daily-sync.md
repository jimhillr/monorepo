---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel management app / Phase 7: daily sync into the repo"
order: 70
added: 2026-12-06
---

A daily workflow `sparkhill-expert-sync.yml` (with its scheduled-process doc) reads new tracings and open feedback from Blue Eel's own `jimhillr-blue-eel` database with a read-only D1 token held only by that job (credential change, Jim's second approval), and opens one PR: tracings into `sparkhill/tracing/tracings/`, and one `sparkhill/issues/lettering-feedback-<set>-<letter>.md` per letter quoting notes with no names, skipping notes whose author ticked "Don't copy this to the repo" (`keep_out_of_repo`, in `blue_eel_feedback`). Marks rows taken up when it lands, and done in a version when a letter PR bumps the version and deletes the issue. Needs phases 4 and 5. Design section 7 of the [plan](../docs/plans/2026-12-blue-eel-management-app.md).
