---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Account IDs, not emails (standards 0056)"
order: 25
added: 2026-12-24
---

Let a product look up an account's current email, items 5 to 7 of [standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md), in the [account service](../../auth_sdk/account_worker/README.md).

- One call takes an account ID and why (`notice` or `check`), and answers the confirmed email, or nothing when it is unconfirmed, blocked, being deleted or unknown. The other takes a typed address and answers an account ID or nothing, for a confirmed account only.
- Only over the private connection a registered product already has. Ask Auth0 for only the fields used.
- Keep nothing. Log counts by product and reason, never an ID or an address. Cap each product by day and space calls to Auth0 one a second: the Free plan allows about 2 a second for the whole tenant.
- Needs `read:users`, which the [cleanup job](../../auth_sdk/issues/first-sign-in-3-resend-and-remove.md) also adds. If that hasn't landed, add it here in `infra/docs/secrets.toml` and the runbook, and say in both that it now serves this too. Jim approves the Infra Mint run.
- Tests for each kind of no answer, the cap, and Auth0 being down.
