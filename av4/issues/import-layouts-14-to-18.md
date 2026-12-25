---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 62
added: 2026-12-24
---

`av4_import` refuses a database at layouts 14 to 18 as newer; 5.12.8 writes layout 18, so its customers cannot import yet. Do this once `av4_core` has the layout 18 tables (docs/legacy/layout-18.md). The steps, all small: raise `NEWEST` in `import/src/layout.rs` to 18; add the new columns to `import/src/columns.rs` (Customers Gender, Language, Picture URL; Orders Notes, Special Price, BO Message Original, Delivered; Products Notes, Special Price; Options Rep State, Rep Zip, Rep Country, Points Title1 to 9, Baseline Price Update Flag) and the new tables Inventory, Translations and ExeHistory; add to `import/src/upgrade/mod.rs` whatever 5.12.8 set on those columns when it upgraded from 13, under `if before < 18` (AVF-126; the steps were read from the program and are in docs/legacy/layout-18.md, "What the upgrade to 18 does": delivered marks onto the order, stock on hand moved into inventory, the back order message copied, and the starting values for customers and options); let the made-up databases in `import/tests/common/made_up.rs` go up to 18 and extend the tests that loop over layouts. The test `avf_007_every_column_of_layout_13_is_mapped` checks the column map against the schema only while the schema is at layout 13: make it check layout 18. Payments Grid Usage is a scratch field and is not carried over. Update docs/legacy/import.md.
