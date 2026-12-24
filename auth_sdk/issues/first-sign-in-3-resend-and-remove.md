---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "A better first sign-in (auth_sdk 0009)"
order: 40
added: 2026-12-24
---

Add **Send it again** and the day 7 removal to [the account service](../account_worker/README.md), items 6 to 8 of [decision 0009](../docs/decisions/0009-first-sign-in-says-what-happened.md).

- `POST` resend: checks the caller's own access token, refuses a `Full` account, and asks Auth0 to send the verification mail (`POST /api/v2/jobs/verification-email`, which the service's `update:users` already covers). At most one every five minutes and five a day for an account, counted in the service's database. Products reach it over their service binding, as for delete.
- Daily sweep: find accounts made more than 7 days ago whose email is still unconfirmed and erase them through decision 0008's steps with no undo window. Listing them needs `read:users` on the service's Auth0 key: a credential and permission change that Jim approves in pane ([iam](../../iam/AGENTS.md), [secrets](../../secrets/AGENTS.md)); say so in the pull request's Attention. Bound each run like the existing sweep.
- An account that confirms on day 6 must not be removed: read the user again right before erasing.
- Pane's Account deletions light counts these like any other erase.
- Tests for the limits, the day 7 edge and the re-read.
