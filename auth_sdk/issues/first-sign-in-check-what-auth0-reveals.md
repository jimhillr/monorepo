---
kind: todo
priority: priority
tags: [agent-generated]
epic: "A better first sign-in (auth_sdk 0009)"
order: 20
added: 2026-12-24
---

Check on the live tenant what Auth0's own pages give away, for item 3 and the Downsides of [decision 0009](../docs/decisions/0009-first-sign-in-says-what-happened.md). Use throwaway accounts on an address we control, and write the answers into the decision's Sources.

1. Sign in to a blocked account with a wrong password. If Auth0 answers "blocked" before the password is right, a stranger could learn an address has an account: change the blocked outcome in `auth_sdk` to the catch-all words and say so in the decision.
2. Sign up with an address that already has an account, and with one that doesn't. Record what the form says for each and whether a setting changes it.
3. Type an address with and without an account on the first sign-in screen (passkeys made it identifier-first). Record whether the next screen differs.
4. As an unconfirmed account, try to add a passkey. If Auth0 allows it, add "remove passkeys" to the day 14 removal's notes and raise the sign-up code trial's priority.
5. Ask for a password reset on an unconfirmed account and record whether the reset also confirms the email.
6. On a test account, update the user with the account service's kind of key (`update:users` only) and record whether the answer carries `email_verified`. The day 7 reminder and day 14 removal lean on it (item 9).

Agents can't sign in to real accounts, so this needs a persona or a test tenant; if neither can do it, write the six steps as one human task with a runbook.
