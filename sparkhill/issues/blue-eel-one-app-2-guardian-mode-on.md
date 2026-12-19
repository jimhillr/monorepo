---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel one app / Phase 2: guardian mode on"
order: 20
added: 2026-12-14
---

Add the guardian persona e2e for Blue Eel's guardian mode ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md), [sparkhill decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 13). Guardian mode and the timed learner session are ON since 2026-12-14, the management app's My learners page is gone (2026-12-15), and Jim's live Guardian sign-in worked on 2026-12-15. Left: a Playwright test that signs in as the guardian persona (auth_sdk decision 0007) in Blue Eel, sees the empty picker of an adult with no learners, adds a learner and starts a session. No app uses `withPersonas` (`auth_sdk/token_check/playwright/persona.ts`) yet, so Blue Eel's `playwright.config.ts` needs the test tenant served and the Worker under `wrangler dev` with `GUARDIAN_SIGN_UP=on`.
