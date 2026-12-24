---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Auth0 exit path
order: 30
added: 2026-12-09
---

Stop keying data by Auth0's `sub`. Today each app's D1 access tables (`{t}_appointments`, `{t}_access_requests`, `{t}_access_history`, from `auth_sdk_authz::access::Sql::migration`), sealed grants and product data are keyed by it, so a move to a vendor that can't keep Auth0's `user_id` needs a one-time remap ([export runbook](../docs/runbooks/auth0-user-export.md#our-user-ids-sub-and-the-d1-access-store)). Design an `auth_sdk` change where each product keys by its own user id and keeps a link table of `(iss, sub)` pairs, linked by the exported account ID and never by email (an email can change hands, and people may change theirs), and every check compares `iss` with `sub`. That also enables Accept-any (two issuers on at once) on row 7 of the [vendor register](../../reliability/docs/vendors.md#7-sign-in). The history table is append-only and hash-chained: never rewrite it; record a move as a new row. Cheapest while there are few users; propose it as an auth_sdk decision first.
