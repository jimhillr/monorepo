---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 1: adults and learners"
order: 10
added: 2026-12-13
---

Finish phase 1 of the [learner rights plan](../docs/plans/2026-12-guardian-learner-expert-rights.md) for [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) before `GUARDIAN_SIGN_UP` can turn on. Built and off: the management Worker's `/api/guardian` and `/api/learner/pair` ([Worker README](../blue_eel_manage_worker/README.md#guardians-and-their-learners)), the management app's My learners page (`blue_eel_manage/src/guardians/`, hidden until the Worker answers it) and Blue Eel's pair prompt (`blue_eel/src/pairing.rs`, `src/components/pair_prompt.rs`), held together by `blue_eel_manage_worker/tests/guardians-wire.json`. Still to build: a rate limit on wrong pairing codes per learner key and on wrong invite codes per account (for example 5 wrong codes an hour, then a 429 the app and Blue Eel explain), with tests; and e2e cases in `blue_eel_manage_worker/tests/e2e.rs` for both routes with the switch on (confirm adult, add a learner, make a code, pair with a learner key, unpair, invite and accept), run against `wrangler dev` with `GUARDIAN_SIGN_UP=on` and a test `consent.toml` that opens one country. The privacy page and the expert agreement are in [blue-eel-rights-1-privacy-page](blue-eel-rights-1-privacy-page.md).
