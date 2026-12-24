---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 15
added: 2026-12-24
---

The program customers run is 5.12.8 (January 2013); the source is 5.8.30 (docs/legacy/newer-release.md). Work out what 5.12.8 does that 5.8.30 does not, and write a requirement for each: (1) get the layout of a database made by 5.12.8 (Jim has no newer source and none of the databases he gave was made by 5.12.8, so either read the layout from the table and field names inside the program, or make a new, empty database by running the demo on Windows) and list every table and column added since layout 13; (2) read the 5.12.8 help pages and the program's own messages and menus for each added feature (inventory, order line notes and special prices, delivered and deposited marks, add-on orders, translations, the invoice image); (3) rebuild orders saved by 5.12.8 with `order::build` and list any total that differs from the 5.8.30 sums. Jim chose on 2026-12-24: the port matches 5.12.8, built on the 5.8.30 source. Port from the source first, then add each 5.12.8 difference as its requirement is written.
