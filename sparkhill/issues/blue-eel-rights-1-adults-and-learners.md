---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 1: adults and learners"
order: 10
added: 2026-12-13
---

Finish phase 1 of the [learner rights plan](../docs/plans/2026-12-guardian-learner-expert-rights.md) for [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md). `GUARDIAN_SIGN_UP` is on since Jim, 2026-12-14 (United States, level 0, the lawyer review HUM-EQXE pending, not blocking), so what is left here hardens it. Built: the management Worker's `/api/guardian` ([Worker README](../blue_eel_manage_worker/README.md#guardians-and-their-learners)) and the management app's My learners page (`blue_eel_manage/src/guardians/`, shown once the Worker answers it), held together by `blue_eel_manage_worker/tests/guardians-wire.json`; Blue Eel's guardian mode has the same page (`blue_eel/src/components/my_learners.rs`, decision 0006 item 13), tested against the same file. Device pairing was taken out on 2026-12-13 (decision 0006 item 4). Still to build here: a rate limit on wrong invite codes per account (for example 5 wrong codes an hour, then a 429 the app explains), with tests; and e2e cases in `blue_eel_manage_worker/tests/e2e.rs` for `/api/guardian` with the switch on (confirm adult, add a learner, invite and accept), run against `wrangler dev` with `GUARDIAN_SIGN_UP=on` and a test `consent.toml` that opens one country. The tablet side, a timed learner session, is built and off in Blue Eel ([learner_session.rs](../blue_eel/src/learner_session.rs), its client ID set on 2026-12-14; practice kept per learner ID; follow-ups [sign-in strength](blue-eel-learner-session-sign-in-strength.md) and [guardian mode on](blue-eel-one-app-2-guardian-mode-on.md)); the privacy page and the expert agreement are [blue-eel-rights-1-privacy-page](blue-eel-rights-1-privacy-page.md).
