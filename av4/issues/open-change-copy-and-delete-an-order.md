---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 51
added: 2026-12-26
---

Port the order rules that sit between a saved order and the order grid into `av4_core::order`, so the Order entry screen only has to draw them. `order::save` exists; these do not (AVF-053, AVF-054, AVF-056, AVF-059). Found by the [white-box review of 2026-12-26](../docs/reviews/2026-12-26-white-box-review.md).

- **Open** (`Av4_Order.frm`, the load of a saved order): only item rows go to the grid; the switches, one-time discount, special charge, entered date, delivered and summarized ticks come from the saved rows; the warnings for switches that are off.
- **Change**: delete the saved order, sort by the print sequence option, save as a new order under the lowest unused number in the current campaign with the first entered date; payments stay under the old number.
- **When back orders are processed**: on whenever a line is flagged B, S or U, and then the back order campaign must be later than the current one or the save stops with the original's message; its starting value is the next campaign, wrapping at "last campaign number of the year".
- **Delete**: the order's rows go, its payments stay.
- **Copy** an order to a new one.

Tests come first, with expected values read from `Av4_Order.frm`. The lookup marks and the product list update on save are in [their own to-do](order-lines-keep-their-lookup-marks.md).
