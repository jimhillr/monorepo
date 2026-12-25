---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Account IDs, not emails (standards 0056)"
order: 60
added: 2026-12-24
---

The privacy inbox keeps the sender's address so mail can be answered, which [standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md) allows as an exception. It also has an index on `envelope_from` to count a sender's recent mail, which uses the address as a reference. Count by a hash of the address in its own column instead, and drop the index in a later change. Do it with the move of the inbox into a library, if that comes first.
