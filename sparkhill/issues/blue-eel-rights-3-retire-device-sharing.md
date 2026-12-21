---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 3: guardian-approved grants"
order: 32
added: 2026-12-21
---

Retire decision 0005's device-keyed sharing now that guardian-approved grants exist ([decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) items 4 and 5). Blue Eel's Share panel (`blue_eel/src/share.rs`) still sends a device key (`Authorization: Learner <key>`) to `/api/learner/grants` and `/api/learner/tracings`, and the Worker keeps those grants in `blue_eel_learner_grants` ([`blue_eel_manage_worker/src/learners.rs`](../blue_eel_manage_worker/src/learners.rs)). Move the panel to `/api/grants` `ask` with the guardian's session token and the learner's ID (after [the grant pages](blue-eel-rights-3-grant-pages.md)), move the expert's Learners page to `held` grants, then remove the device routes, the `Learner` key and their rate limits, and drop the decision 0005 tables in a migration (they hold nothing: `LEARNER_SHARING` was never on), with their notice items and the README rows. Keep the tracings and letter counts' shape for the session progress work. Update decision 0005's status to superseded by 0006 item 5.
