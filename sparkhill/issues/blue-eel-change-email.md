---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Change your account email"
order: 30
added: 2026-12-24
---

Let a guardian, educator, expert or admin change their account email in Blue Eel, the first product to have it: [account decision 0001](../../account/docs/decisions/0001-change-your-account-email.md). After step 1 of moving off stored emails, [names, labels and lookups](../blue_eel_manage_worker/README.md#names-labels-and-emails), is live and [the account service can do it](../../account/issues/change-email-2-account-service.md).

- **Change email** beside **Delete my account**, the code step, and the **This wasn't me** page, all in Blue Eel's look. Put the screens in the shared component the decision names, so other products only add their colors and name. Never on a child's screen or in a learner session.
- When told that an account's email changed, delete that account's open requests in one batch. Don't touch `seen_at`: a change made in another app isn't a sign-in here. Before the change, list what will be cancelled.
- Say it in `docs/privacy/learner-notice.toml` and the user guide.
- Tests: a change made in another product moves the next guardian notice to the new address; an open request is deleted; an expert is found by the new email and not the old one; shares and levels are unchanged; a new account on the old address sees nothing.
- Before and after screenshots in the PR.
