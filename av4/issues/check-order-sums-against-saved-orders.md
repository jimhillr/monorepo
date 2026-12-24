---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 20
added: 2026-12-24
---

The tax rounding in `av4_core` was checked against about 16,700 orders the original saved (docs/legacy/order-math.md). Do the same for the rest of an order: rebuild every saved order in the legacy test databases from its item rows with `order::build` and compare each total row (line discounts, special discount, processing charge, tax 2, surcharges, grand total). The option settings an order was saved under are in that database's Options and Customers tables. Read the databases where they are, keep only counts and amounts, and never copy a row into the repository (docs/legacy/what-stays-out.md). Write any rule the comparison corrects as a test with made-up data. Can be worked at the same time as the other steps. Line discounts are the open case: the original rounded a binary Double there (`Round(UnitTotal * DiscountPercent / 100, 2)`), and the port rounds the exact decimal, so compare every LDISCOUNT2 row and every item's discount applied where the result ends in half a cent. Add tests the review asked for: tax after discounts with an untaxed discounted line, and tax 2 on tax 1 together with tax after discounts. Also settle how a negative amount is shown when Windows was not set to US formats, and cut text to the original field lengths (AVF-097).
