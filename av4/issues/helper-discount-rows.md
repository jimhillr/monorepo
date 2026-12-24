---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 30
added: 2026-12-24
---

Port the business helper discount (AVF-052): the `HELPERDISC` rows `gSaveOrderRS` adds when the customer is a business helper with invoice detail on. It sums, per earnings type, the helper's percent of the item totals of every order in the campaign whose helper number is this customer, on discounted totals when the customer is set that way, and adds one "**  Helper Discount - " row per type to the order and to the grand total. It needs the database, so it belongs beside `order::save`. Write the tests first, by hand from the original's SQL (docs/legacy/order-math.md).
