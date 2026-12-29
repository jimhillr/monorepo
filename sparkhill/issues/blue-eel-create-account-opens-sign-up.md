---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Make **Create a free account** open the sign-up form. Today it opens Blue Eel's Sign in page, then **Sign in or create an account** opens a form headed "Welcome. Log in to jimhillr", where a new person has to find the small Sign up link. Keep the page that says what an account adds, but head it for someone creating one, and send `screen_hint=signup` with the request when they came from Create ([learner_session.rs](../blue_eel/src/learner_session.rs) `authorize_base`; Auth0's [Universal Login page](https://auth0.com/docs/authenticate/login/auth0-universal-login/universal-login-vs-classic-login/universal-experience) lists it with `prompt=login`, which we already send). **Sign in** keeps opening the log-in form. The form's product name is [sign-in-names-the-product](../../auth_sdk/issues/sign-in-names-the-product.md). Found by the [2026-12-24 visit as a newcomer](../docs/audits/2026-12-24-anonymous_visitor-anonymous-visit.md).
