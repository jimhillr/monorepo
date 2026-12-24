---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "A better first sign-in (auth_sdk 0009)"
order: 40
added: 2026-12-24
---

Add **Send it again**, the day 7 reminder and the day 14 removal to [the account service](../account_worker/README.md), items 6, 8 and 9 of [decision 0009](../docs/decisions/0009-first-sign-in-says-what-happened.md). All of it runs by itself: no person approves or starts anything, nothing is added to pane, and the service's Auth0 key keeps the two permissions it has.

- `POST` resend: checks the caller's own access token, refuses a full account, and asks Auth0 to send the verification mail (`POST /api/v2/jobs/verification-email`, which `update:users` covers). At most one every five minutes and five a day for an account, counted in the service's database. Products reach it over their service binding, as for delete.
- A table of unconfirmed accounts: the account ID, the day it was made, which products saw it, when it was reminded. No email. A product adds a row when it sees a limited or confirm-only token and removes its mark when it sees a full one; both arrive over the product's binding with the person's token, which the service checks itself.
- Daily sweep, bounded like the existing one. At day 7: update the user at Auth0 (a harmless `app_metadata` note that it was reminded), read `email_verified` from the answer, drop the row if confirmed, otherwise send the verification mail once. At day 14, and never sooner than 7 days after the reminder: the same check, then erase through decision 0008's steps with no undo window.
- First prove on a test account that the update's answer carries `email_verified` ([check 6](first-sign-in-check-what-auth0-reveals.md)). If it doesn't, stop and build only the resend and the reminder; removal then waits for Jim's answer on `read:users` (one Infra Mint run), as the decision's Downsides say.
- A read route for a product's admin page: the rows that product saw, with the dates, for item 10's view.
- Never search Auth0's users, and never remove an account that isn't in the table.
- Tests for the limits, the day 7 and day 14 edges, a confirm on day 13, and a reminder that is sent only once.
