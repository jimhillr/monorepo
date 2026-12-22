---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 3: guardian-approved grants"
order: 33
added: 2026-12-22
---

Bring a shared learner's practice to the expert or educator who holds a live grant ([decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 5). Decision 0005's device-keyed sharing sent each finished tracing with a device key and is retired (2026-12-22), so today a grant shows its holder only the learner's nickname and picture (`blue_eel/src/experts/learners/held.rs` says so). During a guardian's learner session, Blue Eel sends each finished tracing with the guardian's token and the learner's ID, and the API Worker keeps it only while a live grant for that learner carries `progress` (tries and passes per letter or word) or `drawings` (the newest 3 of each), in the shape `blue_eel_manage_worker/src/progress.rs` and `tests/progress-wire.json` keep, with its checks. Nothing from before the grant went live, and nothing when no grant covers it. The holder sees the progress table and the drawings on **Learners shared with me** after **Open**; the retired page's view and drawing code are in git history before this to-do was added (`blue_eel/src/experts/learners/view.rs` and `drawing.rs`, `blue_eel/src/share.rs` `tracing_json`). New tables join `docs/privacy/learner-notice.toml` (level 2), the Data page, the export, the delete batch and the restore replay, and phase 4's retention deletes them with the grant. Add an end-to-end test against the real Worker (`e2e/manage-worker.ts`), with the learner's name in no request. About 2 sessions, $0.
