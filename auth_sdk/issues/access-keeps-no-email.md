---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Account IDs, not emails (standards 0056)"
order: 29
added: 2026-12-24
---

Keep no email in the shared roles library's tables once a request is answered, once for every product that uses them ([standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md), items 3, 5 and 7). The keys already are account IDs (`sub`), but `<tenant>_appointments` in `authz/src/access/sql.rs` copies the email in and keeps it, the first admin's too. Do it before [Bear Down's sign-in](../../bear_down/issues/flags-personas-7b-auth0-api.md), while Bear Down's tables are empty.

- An appointment holds a label the approving admin writes ("Ana, school therapist") in place of `email`; one with an `@` is refused. Someone with no label shows as their level and the day it was given. Drop `refresh_email` from the stores.
- The People and access page, the Flags page and their histories show the label, never an email. A request still shows the name and email it carries until it is answered, then its row goes.
- Blue Eel's tables hold real people, so they move in the steps the decision gives (add, stop, remove). An app with empty tables changes in one migration.
- Tests: no access or flag table holds an email after an approval, or after the first admin gets in.
