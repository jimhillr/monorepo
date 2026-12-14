---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 1: adults and learners"
order: 10
added: 2026-12-13
---

Finish phase 1 of the [learner rights plan](../docs/plans/2026-12-guardian-learner-expert-rights.md) for [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) before `GUARDIAN_SIGN_UP` can turn on. Built and off: the management Worker's `/api/guardian` ([Worker README](../blue_eel_manage_worker/README.md#guardians-and-their-learners)) and the management app's My learners page (`blue_eel_manage/src/guardians/`, hidden until the Worker answers it), held together by `blue_eel_manage_worker/tests/guardians-wire.json`. Device pairing was taken out on 2026-12-13 (decision 0006 item 4). Still to build here: a rate limit on wrong invite codes per account (for example 5 wrong codes an hour, then a 429 the app explains), with tests; and e2e cases in `blue_eel_manage_worker/tests/e2e.rs` for `/api/guardian` with the switch on (confirm adult, add a learner, invite and accept), run against `wrangler dev` with `GUARDIAN_SIGN_UP=on` and a test `consent.toml` that opens one country. The tablet side, a timed learner session, is built and off ([learner_session.rs](../blue_eel/src/learner_session.rs); follow-ups [client ID](blue-eel-learner-session-client-id.md), [progress per learner](blue-eel-learner-session-progress.md) and [sign-in strength](blue-eel-learner-session-sign-in-strength.md)); the privacy page and the expert agreement are [blue-eel-rights-1-privacy-page](blue-eel-rights-1-privacy-page.md).
