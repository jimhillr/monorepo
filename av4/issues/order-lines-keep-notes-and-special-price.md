---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 31
added: 2026-12-24
---

Release 5.12.8 saves a note, a special price, the first back order message and a delivered mark with every order row (AVF-124, AVF-130; columns in `core/src/db/layout_18.sql`). Add them to `order::Item` and to saving and reopening an order in `order::store`, so they come back as typed, and keep `bo_message_original` as the first message a row was given when a back order moves on. The special price is stored only, with no effect on the sums, until issues/check-the-port-against-a-5-12-8-database.md says what it does.
