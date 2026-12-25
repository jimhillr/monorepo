---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Account IDs, not emails (standards 0056)"
order: 10
added: 2026-12-24
---

Let a table hold a name and email only while a request or invitation is open, items 2 to 4 and 9 of [standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md).

- A table can be declared as requests or invitations, naming its email, name, account ID and end date columns.
- One way to close a row, for every reason, that erases the email and name or deletes the row. Accepting an invitation puts the account ID on in the same write.
- A sweep that closes rows past their end date, and a refusal of more than 30 days.
- A write that deletes one account's open requests, for an email change or a delete.
- No way to filter, index or join on the email or name.
- The schema check refuses a column named like an email, mail address or phone in any other table, with the rule's ID in the message. It takes a declared exception until [Blue Eel's old columns](../../sparkhill/issues/blue-eel-emails-3-remove.md) are gone.
- Tests for each, and a section in the user guide.
