---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 1: the app, on Linux"
order: 35
added: 2026-12-29
---

Let grown-ups sign in to the native app as on the website ([decision 0009](../docs/decisions/0009-native-apps.md) item 3), through the system's browser with `auth_sdk`'s native flow (`native::loopback::sign_in`). `device.js`'s `session.signIn`, the return from it and `session.signOut` are the only calls that change; learner sessions, sharing, classes, the experts' pages and **Delete my account** then run the website's own code. Tokens stay in memory, as on the website. Add a native Auth0 application for Blue Eel in the `infra` stack (`app_type = "native"`, the loopback callbacks); it is a credential change, so its run waits for Jim. Build and test against the pretend tenant first: sign in, start a learner session, end it, delete the account, in the window. The app's own sender (`blue_eel/src/native/servers.rs`) already allows the sign-in's address. If `auth_sdk` turns on `webbrowser`'s `hardened` feature here, `mailto:` links stop opening (`blue_eel/src/native/links.rs`).
