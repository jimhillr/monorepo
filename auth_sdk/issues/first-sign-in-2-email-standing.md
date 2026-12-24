---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "A better first sign-in (auth_sdk 0009)"
order: 30
added: 2026-12-24
---

Give every product one reading of an account's email standing, item 4 of [decision 0009](../docs/decisions/0009-first-sign-in-says-what-happened.md).

- `auth_sdk_token_check`: read a new claim, `https://jimhillr.com/unconfirmed_since` (when the account was made, in seconds), beside `EMAIL_CLAIM`. Answer `Full(email)`, `Limited { until }` for the first 24 hours, or `ConfirmOnly`. A token with neither claim is `ConfirmOnly`, so an old token or a missing claim fails closed.
- Keep the 24 hours, the 7 days and the 14 days as constants in one place, used by the account service too.
- Unit tests for each standing and the edges (exactly 24 hours, a claim in the future, both claims present means `Full`).

Nothing changes for users until the Action sends the claim ([last step](../../infra/issues/first-sign-in-5-action-lets-unconfirmed-in.md)).
