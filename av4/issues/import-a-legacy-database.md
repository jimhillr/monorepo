---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 60
added: 2026-12-24
---

Customers must be able to open their old `.AV4DB` file (AVF-007). It is a Microsoft Jet 4 database at any layout from 2 to 13. First decide how to read it from Rust with nothing extra to install: a Jet reader in Rust, or a small converter customers run once. Then write `av4_import`: copy each table into the SQLite layout (docs/legacy/database.md), upgrade old layouts the way `Av4_Load.bas` does (payments were order rows before layout 13), encrypt the card fields on the way in (AVF-009), never copying them in the clear, and check that every order's grand total and every customer's balance come out the same. Test with made-up databases built in the old layouts; real ones are read only where they already are.
