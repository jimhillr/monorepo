---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 4: accounts"
order: 120
added: 2026-12-24
---

Bring grown-ups' accounts into the native app ([decision 0009](../docs/decisions/0009-native-apps.md) item 3). First write its own plan for Jim: sign-in through the system browser with `auth_sdk`'s native flow (iPad and computers work; Android needs [phase 5b](../../cahokia/mobile/issues/native-sign-in-phase-5b-android-callback.md)), a native Auth0 application through IaC, a parental gate in front of anything that leaves the app, learner sessions, bringing the tablet's practice into an account, **Delete my account** in the app, and the API Worker keeping old app versions working. The stores' privacy answers change from "nothing collected", and keeping a child's practice needs the consent of [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) and HUM-EQXE.
