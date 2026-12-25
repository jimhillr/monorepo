---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Change your account email"
order: 20
added: 2026-12-24
---

Build the change in the [account service](../../auth_sdk/account_worker/README.md), items 2 to 10 and 13 to 15 of [account decision 0001](../docs/decisions/0001-change-your-account-email.md), after [the check](change-email-1-check-auth0.md).

- Ask: the person's access token, an ID token whose `auth_time` is under 10 minutes old (its `email` is the old address), and the new address. Refuse during a delete, inside 14 days of a change, and for a day after a take-back. Answer the same whether or not the address has an account.
- Confirm: six digits, 15 minutes, five tries, kept only as a hash. Then switch, and only then say an address is in use.
- Tell the old address, with a 256-bit link token kept only as a hash. The link carries it after `#`, so it never reaches a log, and opens on the origin of the product that asked, which is listed with the product and never taken from the request.
- Take back: the five steps in order, each safe to repeat, finished by the hourly run if one fails. Handle an old address that is taken.
- Tell every product whose email changed, never the address, through the path delete uses, and count a product that hasn't answered for a day in `/v1/stuck`.
- Erase the row when the account is erased, the old address at 14 days, and the new one when it is set or its code runs out.
- The limits in item 15, and never an address or account ID in a log.
- `delete:authentication_methods` in `infra/docs/secrets.toml` and the account service's runbook, which also says today that this service never changes an email or password. Jim approves the Infra Mint run.
- A `send_email` binding held to one sender, following `standards/docs/email.md`; add the mails to its list.
- An entry in the project's threat model for account takeover by email change.
- End-to-end test with the stand-in Auth0: change, wrong code, expired code, address in use, take-back, take-back with the old address taken, a product that is down, and a failure at each take-back step.
