---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel one app / Phase 2: guardian mode on"
order: 20
added: 2026-12-14
---

Switch on guardian mode in Blue Eel ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md), [sparkhill decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 13) and take My learners out of the management app. Phase 1 put My learners inside Blue Eel's guardian sign-in, behind `learner_session::ON`, which waits for Jim's [sign-in strength](blue-eel-learner-session-sign-in-strength.md) choice (asked 2026-12-14); a session's practice is kept per learner ID since 2026-12-14. Then check in a debug build against the live tenant (a sandbox can't reach Auth0) that Guardian sign-in (client ID `n9xLJ1kQfqMVt7KJknTYv0FfMRf67qfE`) asks for the password, comes back to Blue Eel with a token, and that Auth0's logout returns to the site, and set `ON` in `learner_session.rs` to `true`. Once ON is true and deployed: delete `blue_eel_manage/src/guardians/` and `Page::Guardian`, drop 'How guardian accounts work' from `docs/user/management-app.md`, and add a Playwright test that signs in as the guardian persona (auth_sdk decision 0007) in Blue Eel, adds a learner and starts a session. The Worker already answers `/api/guardian` from Blue Eel's origin. Turning ON on is a needs-human PR.
