---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 1: adults and learners"
order: 10
added: 2026-12-13
---

Finish phase 1 of the [learner rights plan](../docs/plans/2026-12-guardian-learner-expert-rights.md) for [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md). `GUARDIAN_SIGN_UP` is on since Jim, 2026-12-14 (United States, level 0, the lawyer review HUM-EQXE pending, not blocking), so what is left here hardens it. Built: the management Worker's `/api/guardian` ([Worker README](../blue_eel_manage_worker/README.md#guardians-and-their-learners)) and Blue Eel's guardian mode with My learners (`blue_eel/src/components/my_learners.rs`, decision 0006 item 13; the management app's copy was removed on 2026-12-15), held together by `blue_eel_manage_worker/tests/guardians-wire.json`. Device pairing was taken out on 2026-12-13 (decision 0006 item 4). Still to build here: a rate limit on wrong invite codes per account (for example 5 wrong codes an hour, then a 429 the app explains), with tests; and e2e cases in `blue_eel_manage_worker/tests/e2e.rs` for `/api/guardian` with the switch on (inviting a second guardian and accepting; confirming an adult and adding a learner are covered by Blue Eel's `e2e/guardian-worker.spec.ts`), run against `wrangler dev` with `GUARDIAN_SIGN_UP=on` and a test `consent.toml` that opens one country. The tablet side, a timed learner session, is built in Blue Eel ([learner_session.rs](../blue_eel/src/learner_session.rs), its client ID set on 2026-12-14; practice kept per learner ID, on since 2026-12-14; a guardian adding a learner and starting their session is tested end to end against the real Worker in `blue_eel/e2e/guardian-worker.spec.ts`); the privacy page (`blue_eel/src/pages/privacy.rs`) and the expert agreement (`blue_eel_manage/src/agreement.rs`) are built.
