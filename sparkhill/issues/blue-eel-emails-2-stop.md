---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Account IDs, not emails (standards 0056)"
order: 40
added: 2026-12-24
---

The rest of step 2 of [standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md). Since 2026-12-31 nothing in Blue Eel [reads or fills](../blue_eel_manage_worker/README.md#names-labels-and-emails) `email` on `blue_eel_appointments`, `blue_eel_access_grants` and `blue_eel_adult_seen`. But the columns are `NOT NULL` with no default, so every new row still names them, with an empty string. A migration that drops them now would break those writes. Two pull requests, in this order:

1. **A migration on its own.** Make `email` on the three tables `TEXT NOT NULL DEFAULT ''`. SQLite can't change a default in place, so each table is rebuilt with its rows, indexes and triggers (migration 0037's on the appointments too). The code on main works before and after it.
2. **Code on its own, once that is live.** Stop naming the columns: `src/access/no_emails.rs`, `approve` in `src/grants.rs`, `signed_in` in `src/retention.rs`, `src/closing.rs`, `src/persona/sample/students.rs`, `restore/replay-deletes.sql`, and the three `Column::new("email", ...)`. Then nobody uses the roles library's `Names::Emails`, `Names::Moving`, `with_emails` or `moving` but the tests that pin migrations 0001 and 0037: drop them, and keep those two migrations' text as it is. Fix the links to this file in `auth_sdk`.
