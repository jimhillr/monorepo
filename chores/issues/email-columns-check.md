---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Account IDs, not emails (standards 0056)"
order: 20
added: 2026-12-24
---

Add `chores email-columns` to the audit: fail any migration (`*.sql`), `CREATE TABLE` in Rust or `product_db` column that stores an email anywhere but a request or invitation table, for PID-101 and PID-102 in [account-ids.md](../../standards/docs/account-ids.md). It covers tables made without `product_db`, such as the access tables and the privacy inbox.

- Judge the schema that results from all of a database's migrations, so a column a later one drops doesn't count.
- `standards/email-columns.toml` lists what is allowed, each with a reason and, unless it is a standing exception, the to-do that removes it. Start it from the table in [decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md#what-breaks-the-rule-today). An entry that no longer matches fails, so the list only shrinks.
- Match names such as `email`, `mail_to`, `from_addr` and `envelope_from`; a test holds the list of names. A request or invitation table must also have an end date column. It can't see an email inside a JSON or note column, and says so in its help.
