---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 53
added: 2026-12-26
---

Use the original's Visual Basic number reading wherever it used `IsNumeric` or `Val`, and check the odd cases on Windows. Found by the [white-box review of 2026-12-26](../docs/reviews/2026-12-26-white-box-review.md); a fuzzed side-by-side run will type these.

Done on 2026-12-26: `av4_core::text::is_numeric` and `text::val`, written from the Visual Basic documentation with tests (`core/tests/numbers.rs`), and `products::catalog_number::as_typed` now asks `is_numeric`, so "12.345" gets its dash as "12.-345" the way the original did.

Still to do:

- Use `is_numeric` where the screens to come need it: the line discount cell, padding a page to three digits, the quantity, campaign and price cells (`Grd_Orders_BeforeColUpdate` in `Av4_Order.frm`), and the Amount cells of the totals, expenses and mileage grids (`Av4_Totals.frm`; `totals::typed_amount_due` still takes less than `IsNumeric` did, and what the grid then stored for "(5)" or "5-" has to be seen on Windows).
- Use `val` for the one-time discount percent and the special charge amount when the Order screen hands over typed text (`gSaveOrderRS`), and for the year and campaign lists on reports. `products::stock` has its own exact reader for the stock question; give it `&H` and `&O` or move it onto `val`.
- Check against the 5.12.8 demo in the side-by-side run before relying on the corners: a space between a sign or dollar sign and the digits, a comma in an odd place (",5", "1,,2"), a dollar sign with a power of ten, a sign before `&H`, two signs in a row, and what happens where Visual Basic stopped with an overflow error.
