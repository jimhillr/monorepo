---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "A better first sign-in (auth_sdk 0009)"
order: 60
added: 2026-12-24
---

Let an unconfirmed account sign in, item 4 of [auth_sdk decision 0009](../../auth_sdk/docs/decisions/0009-first-sign-in-says-what-happened.md). Last step: only after [every product holds back](../../auth_sdk/issues/first-sign-in-4-products-hold-back.md) and [Send it again, the reminder and day 14 removal](../../auth_sdk/issues/first-sign-in-3-resend-and-remove.md) are live.

- In [`auth0.rs`](../src/stacks/auth0.rs), the `verified-email-for-managers` Action no longer calls `api.access.deny` for an unconfirmed email. It sets `https://jimhillr.com/unconfirmed_since` from `event.user.created_at` and still sets the email claim only when `email_verified` is true. No new Action: Auth0 Free allows 5 Actions and Forms together.
- If a refusal is still wanted anywhere, it carries the fixed code `email_not_confirmed`, never a sentence.
- Reword the verification mail as item 10 says, on the template the thread "Use account.jimhillr.com in sign-in emails" changed; follow [email.md](../../standards/docs/email.md).
- This is an Auth0 change through Infra Apply, which Jim approves. Read the plan first: only the Action's code and the mail template may change.
- After the apply, walk a new account: signs in at once, sees the line, **Send it again** works, the link confirms, the next sign-in is full.
