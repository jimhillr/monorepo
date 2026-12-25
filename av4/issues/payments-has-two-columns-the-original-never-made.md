---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 17
added: 2026-12-24
---

`core/src/db/schema.sql` gives `payments` the columns `delivered` and `banked` ("Payments Delivered", "Payments Banked"). Neither release makes them: the two lines are switched off in `Av4_Load.bas` of 5.8.30, and 5.12.8 does not make them either (docs/legacy/layout-18.md). The marks are on the order's rows (`payment_delivered`, `payment_banked`) and, from layout 18, in `orders.delivered`. Remove the two columns and anything that reads them, once the payments and import work in flight has landed.
