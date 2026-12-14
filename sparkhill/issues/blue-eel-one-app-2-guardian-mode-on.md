---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel one app / Phase 2: guardian mode on"
order: 20
added: 2026-12-14
---

Switch on guardian mode in Blue Eel ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md), [sparkhill decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 13) and take My learners out of the management app. Guardian mode and the timed learner session are ON in Blue Eel since 2026-12-14 (Jim chose "Keep MFA, 60-minute cap", decision 0006 item 4 amended; practice kept per learner ID). Left: once that deploy is live, someone at a real browser (a sandbox can't reach Auth0) checks once on <https://blue-eel.jimhillr.com> that Guardian sign-in asks for the password and second factor, comes back to Blue Eel signed in, and that a session's end returns to the site. Then delete `blue_eel_manage/src/guardians/` and `Page::Guardian`, drop 'How guardian accounts work' from `docs/user/management-app.md`, and add a Playwright test that signs in as the guardian persona (auth_sdk decision 0007) in Blue Eel, adds a learner and starts a session. The Worker already answers `/api/guardian` from Blue Eel's origin.
