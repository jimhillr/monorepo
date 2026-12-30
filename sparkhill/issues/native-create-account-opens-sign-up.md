---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-30
---

Make **Create an account** open the sign-up form in the native app too, as on the website. The website sends `screen_hint=signup` (`create_account_js` in [learner_session.rs](../blue_eel/src/learner_session.rs)), but the app builds its own request in [native/sign_in.rs](../blue_eel/src/native/sign_in.rs), which reads only the page to come back to, so it opens the log-in form. `Ask` in [auth_sdk's native.rs](../../auth_sdk/src/native.rs) needs a way to ask for the sign-up form, and `session.signIn` a way to say so.
