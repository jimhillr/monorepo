---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Admin in the app / Phase 4: admin review and weekly report"
order: 40
added: 2026-12-14
---

The tracking and review half of [decision 0006](../docs/decisions/0006-admin-is-an-in-app-role.md) item 8, which reconciles in-app admin grants with [iam decision 0001](../../iam/docs/decisions/0001-iam-domain.md). In the app: every 90 days the People and access page asks an admin to re-confirm the admin list, logged in history with reason `review`, and a missed review shows a notice to every admin. In the weekly check ([access-history-weekly-check](access-history-weekly-check.md), build it first or together): for each app, rebuild the admin list from the hash-chained history, report any admin row the history doesn't explain, and report the admin count and the number of admin changes since last week to Jim in the human issues digest, as numbers only, never a sub or email. Amend iam decision 0001 item 1 and `iam/AGENTS.md` to point here for staff grants in products.
