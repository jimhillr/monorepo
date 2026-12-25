---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Account IDs, not emails (standards 0056)"
order: 28
added: 2026-12-24
---

Make `AUTHZ_BOOTSTRAP_ADMIN` hold Jim's account ID instead of their email, item 8 of [standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md), which amends [decision 0006](../docs/decisions/0006-admin-is-an-in-app-role.md) item 4. After the admin roles library work (PR 2116) has landed.

- The library compares the secret with the sign-in's `sub`. It still needs a confirmed email, the management audience and no admin yet. A value with an `@` matches nobody, and says so in the log without printing it.
- The human task and the job that write the secret ask for the account ID. If the email has been written already, replace it, with Jim's approval.
- Show people their own account ID on the app's no-access page, so there is a place to copy it from.
- Add the amendment to decision 0006 and update the runbook. Tests: right ID, wrong ID, an old value with an email, and the same email on another account.
