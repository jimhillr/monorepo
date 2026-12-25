---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 66
added: 2026-12-24
---

Keep the card details box on the Customers screen and encrypt what it saves (AVF-009; Jim chose this on 2026-12-24 over leaving the box out). Write a decision first: which authenticated cipher, where the key lives (it must be outside the database file, for example the operating system's key store, so a copied file alone gives nothing away), what happens to card details when a backup is restored on another computer, and how an imported database's card fields are encrypted on the way in without ever being written in the clear. Follow the post-quantum rule where it applies. Redo docs/threat.toml as a risk model for this. Columns that hold the encrypted values end in `_sealed`; the test `avf_009_no_column_keeps_card_details_in_the_clear` allows only those. Tests use made-up numbers that are not valid card numbers. Never put a real card number, or how the original stored one, in a test, doc, log or commit. Until this is done, `av4_import` leaves the card fields of an imported database out and tells the person how many customers had them (the test `avf_009_card_details_are_left_out_and_the_person_is_told`); when it is done, the import encrypts them on the way in, and that note goes.
