---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel one app / Phase 2: guardian mode on"
order: 20
added: 2026-12-14
---

Switch on guardian mode in Blue Eel ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md), [sparkhill decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 13) and take My learners out of the management app. Phase 1 put My learners inside Blue Eel's guardian sign-in, behind `learner_session::ON`, which waits for [learner progress](blue-eel-learner-session-progress.md) and [sign-in strength](blue-eel-learner-session-sign-in-strength.md). Once ON is true and deployed: delete `blue_eel_manage/src/guardians/` and `Page::Guardian`, drop 'How guardian accounts work' from `docs/user/management-app.md`, and add a Playwright test that signs in as the guardian persona (auth_sdk decision 0007) in Blue Eel, adds a learner and starts a session. The Worker already answers `/api/guardian` from Blue Eel's origin. Turning ON on is a needs-human PR.
