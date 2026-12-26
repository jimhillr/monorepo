---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 62
added: 2026-12-24
---

Let Utilities import a product file as the original did (AVF-073). A product file is `.AV4PD`, a Microsoft Jet 4 database with a `Products` table, or a `.ZIP` holding exactly one. Read its `Products` rows with the Jet reader in `av4_import` (`jet::Database::open` and `table`, see [import](../docs/legacy/import.md)) into `av4_core::products::import::FileProduct` and hand them to `import`, inside one transaction. An older file's table has no campaign year column: ask for the year and campaign (`assigned_campaign`). One without a regular price column passes `reg_price: None`. Keep the original's questions and messages (`Cmd_Import_Click` in `Av4_Utilities.frm`, [walked through here](../docs/legacy/products.md#importing-a-product-file)): a dash option must be chosen, the current database cannot be imported from, a zip with more than one file is refused. Test with product files made up for the test. Check on the 5.12.8 demo what happens with a file from before products had a campaign: in the 5.8.30 source the import's query names the campaign columns, so such a file stops with an error before the year and campaign are asked for, while `products::import` takes it (second white-box pass, 2026-12-26).
