---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Account IDs, not emails (standards 0056)"
order: 40
added: 2026-12-24
---

Step 2 of [standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md), once step 1, [names, labels and lookups](../blue_eel_manage_worker/README.md#names-labels-and-emails), is live everywhere. No migration.

- No code reads `email` on `blue_eel_appointments`, `blue_eel_access_grants` or `blue_eel_adult_seen`, and new rows put an empty string there (they are `NOT NULL`). The two request tables keep theirs.
- Drop the refresh of the stored email at sign-in (`refresh_email` in `blue_eel_manage_worker/src/account.rs`), and the shared library's `Names::Emails` and `Names::Moving`, with every `with_emails` and `moving`: Blue Eel is their only user. The lookups then have no stored email to fall back on: a notice waits, and finding an expert says to try again.
- Leave the email out of the rows kept for an account in its 90 days to undo, and don't put its open requests back.
- Test that step 1's code still works on rows this version writes.
