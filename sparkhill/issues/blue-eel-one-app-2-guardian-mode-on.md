---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel one app / Phase 2: guardian mode on"
order: 20
added: 2026-12-14
---

Finish checking guardian mode in Blue Eel ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md), [sparkhill decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 13). Guardian mode and the timed learner session are ON since 2026-12-14, and the management app's My learners page is gone (its pages moved into Blue Eel on 2026-12-15). Left: someone at a real browser (a sandbox can't reach Auth0) checks once on <https://blue-eel.jimhillr.com> that Guardian sign-in comes back to Blue Eel signed in and that a session's end returns to the site; and a Playwright test that signs in as the guardian persona (auth_sdk decision 0007) in Blue Eel, adds a learner and starts a session.
