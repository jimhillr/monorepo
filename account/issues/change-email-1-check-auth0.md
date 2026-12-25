---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Change your account email"
order: 10
added: 2026-12-24
---

Check on the live tenant, with throwaway accounts on addresses we control, what [account decision 0001](../docs/decisions/0001-change-your-account-email.md) leans on, and write each answer into its Sources. No code. If an answer is no, change the decision first.

1. One `PATCH /api/v2/users/{id}` sets `email` and `email_verified: true`, sends no mail of Auth0's own, and leaves `user_id` as it was. Signing in with the new address, the same password and the same passkey works; the old address no longer does.
2. The change ends the sign-in session in another browser. So does setting a password through the API. If either doesn't, a take-back needs another way to end old sessions, such as the Post-Login Action refusing one that began before it.
3. A password reset mail asked for before the change no longer works after it. If it does, the decision has to say how an old mailbox is shut out.
4. Setting an address another account has is refused, and what the answer looks like.
5. `DELETE /api/v2/users/{id}/authentication-methods` with `delete:authentication_methods` works on the Free plan and removes passkeys.
6. A blocked account that is then unblocked can use `POST /dbconnections/change_password` to set a password.
7. What a phone and a browser show for a passkey made under the old address.

Agents can't sign in to real accounts, so this needs a test tenant; if there is none, write the steps as one human task with a runbook. Do it with the first sign-in checks ([first-sign-in-check-what-auth0-reveals](../../auth_sdk/issues/first-sign-in-check-what-auth0-reveals.md)), which need the same accounts.
