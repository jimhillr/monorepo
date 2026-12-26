---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 54
added: 2026-12-26
---

Sort and match text the way the original's database did. The original left sorting to its Access (Jet) database, with the "General" sort order: capitals and small letters are equal, and punctuation such as the dash in "123-456" and accented letters have that order's own places. Version 6 lower-cases the text and compares it (`PrintSequence::sort` in `core/src/order/store.rs`, `COLLATE NOCASE` in the product and helper discount queries), which agrees for plain letters and digits and may not for dashes, apostrophes, spaces and accents.

It decides the order of an order's items when they are saved by page and catalog number (AVF-044), which product a lookup finds first, the order of a helper's discount rows, and every sorted list and report to come. Found by the [white-box review of 2026-12-26](../docs/reviews/2026-12-26-white-box-review.md).

Find the order first: a made-up database sorted by the 5.12.8 demo in the side-by-side run (catalog numbers with and without dashes, pages such as "C#05-012", names with apostrophes and accents) shows it. Then give `av4_core` one comparison that follows it, as a SQLite collation and a Rust function, and use it everywhere text is ordered or matched.
