---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 16
added: 2026-12-24
---

Nothing handed over was saved by release 5.12.8, so three things read from the program alone are still unchecked (docs/legacy/layout-18.md, "Not known yet"): whether a line's special price changes its total, what the inventory delete flag and the run history's comments hold, and whether 5.12.8's order sums differ anywhere from the 5.8.30 sums in `order::build`. Get a database that 5.12.8 has saved orders in: either one a customer sends for import, or a new one made by installing the demo on Windows and typing made-up customers and orders (with a special price, a note, a line sold from stock and a back order). Then compare its layout with `core/src/db/layout_18.sql`, rebuild each saved order with `order::build`, list any total that differs, and write the special price rule into AVF-124. Read a customer's file only where it is; copy nothing out of it.
