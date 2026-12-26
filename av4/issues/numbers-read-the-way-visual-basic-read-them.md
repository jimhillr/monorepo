---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 53
added: 2026-12-26
---

Read typed numbers exactly as the original's Visual Basic did, in one place in `av4_core::text`, and use it wherever the original used `IsNumeric` or `Val`. Found by the [white-box review of 2026-12-26](../docs/reviews/2026-12-26-white-box-review.md); a fuzzed side-by-side run will type these.

- `IsNumeric` says yes to more than digits: a sign in front or behind, a currency sign, thousands commas, a point, brackets for a negative, a power of ten ("1e3") and `&H` numbers. The original used it for the line discount cell (`Av4_Order.frm`, the discount part of `Grd_Orders_BeforeColUpdate`), for padding a page to three digits, for the quantity cells, and for putting a dash in a six-character catalog number, so "12.345" became "12.-345" there. `products::catalog_number::as_typed` asks for six digits instead.
- `Val` reads the number a text starts with after dropping spaces, tabs and line feeds, knows only a point as the decimal sign, reads a power of ten after `e` or `d`, and reads `&H` and `&O` numbers. The original used it for the one-time discount percent and the special charge amount on an order (`gSaveOrderRS`), for the year and campaign lists on reports, and for the stock question. `products::stock` now reads powers of ten; `&H` and `&O`, and two signs in a row, are still to do and to check on Windows.

Write both with tests worked out from the Visual Basic documentation, then check the odd cases against the 5.12.8 demo in the side-by-side run before relying on them.
