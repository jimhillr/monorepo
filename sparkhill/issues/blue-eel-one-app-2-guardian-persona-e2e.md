---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel one app / Phase 2: guardian mode on"
order: 20
added: 2026-12-14
---

Add a Playwright test that signs in as the guardian persona ([auth_sdk decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)) in Blue Eel, adds a learner and starts a session, against `wrangler dev` of the management Worker with `GUARDIAN_SIGN_UP=on` and the stand-in tenant (`auth_sdk/token_check/playwright/persona.ts`, its `withPersonas` fixture and the `@persona:` tag). Guardian mode is on ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md), [sparkhill decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 13), Jim's live Guardian sign-in worked on 2026-12-15, and the management app's My learners page is gone. Today `blue_eel/e2e/guardian-mode.spec.ts` and `learner-session.spec.ts` mock Auth0 and the Worker; this test runs the real Worker, so it also covers the first-time path (an adult with no learners gets an empty picker, then adds one under My learners). No app uses `withPersonas` yet, so Blue Eel's `playwright.config.ts` needs the tenant and Worker web servers first.
