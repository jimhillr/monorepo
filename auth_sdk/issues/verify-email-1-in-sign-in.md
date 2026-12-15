---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Verify email in the sign-in flow / Phase 1: say it at sign-in"
order: 10
added: 2026-12-15
---

Jim, 2026-12-15, after Blue Eel's Guardian sign-in answered 'Blue Eel couldn't do that: sign in with an email your jimhillr account has verified first': "We should make that error much more clear and also have it part of the auth flow so it's clear it's an auth problem not an app problem." Today the shared Post-Login Action (infra/src/stacks/auth0.rs, `email_action_code`) quietly leaves the verified-email claim out of the token, Auth0 signs the person in, and each app's Worker refuses later in its own words (sparkhill/blue_eel_manage_worker/src/sessions.rs and guardians.rs). Instead, for the audiences that need a verified email (every management API today), have the Action call `api.access.deny` when `event.user.email_verified` isn't true, with a plain reason such as 'Your jimhillr account's email isn't verified yet. Open the link we emailed you when you signed up, then sign in again.' Auth0 then returns `error=access_denied` with that `error_description`. Show it as a sign-in problem, on the sign-in look (auth_sdk access_ui and Blue Eel's learner_session `sign_in_problem`, which today calls every `access_denied` a cancel), never as an app error; keep the Workers' check as a backstop. Hazard: it locks out anyone signed in today with an unverified email, Jim included until he verifies (his Guardian sign-in hit this on 2026-12-14), so land it only after Jim confirms his account shows Email verified. Tests: Action code test in auth0.rs, the apps' render tests for the denied message, and an e2e with a mocked access_denied.
