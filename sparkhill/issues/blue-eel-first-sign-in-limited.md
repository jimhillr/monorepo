---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "A better first sign-in (auth_sdk 0009)"
order: 55
added: 2026-12-24
---

Show a limited account what it can do in Blue Eel, items 10 and 12 of [auth_sdk decision 0009](../../auth_sdk/docs/decisions/0009-first-sign-in-says-what-happened.md). Sparkhill decision 0006 item 2 stands: nothing about a child is kept before the email is confirmed, and the API Worker already refuses those calls.

- The one-line notice from `auth_sdk` on every signed-in adult page, never during a learner session.
- `/welcome` works for a limited account. Each first run (Set up your family, Set up your class, Ask to join) shows the confirm step with **Send it again** in place of its form, instead of the Worker's sentence "sign in with an email your jimhillr account has verified first".
- `/join` shows a limited account only the kind of invitation, as before sign-in, and the confirm step.
- After one day, every adult page is the **Confirm your email to carry on** page.
- The API Worker's "who is this account" answer says the standing and lists nothing waiting for an unconfirmed account. Add the test.
- Blue Eel's admin sees **Unconfirmed accounts** on the access page (the shared piece from `auth_sdk`), for accounts that signed in to Blue Eel. Nothing about it is in pane.
- Extend the guardian and expert journey tests with an unconfirmed persona, and update `sparkhill/docs/user/blue-eel.md` and the privacy page's wording if it mentions the email.
