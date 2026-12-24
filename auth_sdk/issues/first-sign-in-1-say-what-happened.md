---
kind: todo
priority: priority
tags: [agent-generated]
epic: "A better first sign-in (auth_sdk 0009)"
order: 10
added: 2026-12-24
---

Show the right message when a sign-in doesn't finish, items 1 to 3 of [decision 0009](../docs/decisions/0009-first-sign-in-says-what-happened.md). This goes first and alone: it needs no change at Auth0 and no approval run.

- In `auth_sdk`, add one pure function that takes the `error` code, the `error_description` and whether the finishing request threw, and answers one of the six outcomes in item 1's table, with the heading, sentence and buttons for each as constants. Until the Action sends `email_not_confirmed`, match the Action's present sentence (`NOT_YET_VERIFIED` in [`infra/src/stacks/auth0.rs`](../../infra/src/stacks/auth0.rs)) exactly; match "user is blocked" exactly. Never return or print the description itself (item 2).
- Blue Eel: [`device.js`](../../sparkhill/blue_eel/src/device.js) `session.boot` hands the code and description to Rust instead of folding them into `denied` or `failed`, and tells a thrown request from a refused one; `sign_in_problem` in [`learner_session.rs`](../../sparkhill/blue_eel/src/learner_session.rs) uses the shared function. Show the result as a card in the page's main area with `role="alert"`, not the red line at the top left. A learner session still never shows it (sparkhill decision 0008 item 11).
- Tests: one unit test per outcome, a test that a crafted `error_description` is never rendered, and an e2e test that walks `?error=unauthorized&error_description=user%20is%20blocked` and the unconfirmed refusal with a matching `state`.
- Update `sparkhill/docs/user/blue-eel.md` and the [user guide](../docs/user/README.md), with before and after screenshots in the pull request.

The other products follow in [first-sign-in-4-products-hold-back.md](first-sign-in-4-products-hold-back.md). Not the same work as [auth-error-says-what-failed.md](auth-error-says-what-failed.md), which is about what a developer sees for a bad setting.
