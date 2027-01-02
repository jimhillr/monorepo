---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 56
added: 2026-12-24
---

Build what release 5.12.8 calls Inventory (AVF-120, AVF-127; docs/legacy/menus-5-12-8.md): in `av4_core`, adding, changing, finding and deleting inventory rows with the original's checks (a row has a quantity in stock or a quantity sold, not both; quantity is a number; price is valid), taking an order line's quantity out of stock ("Adjust Quantity In Stock"; a stock line has 99 as the campaign ordered from) and recording who bought it and in which campaign; then the window with its Filter menu, and reports 8A to 8D. AVF-072 (stock on hand on the product) describes 5.8.30: say in it that 5.12.8 moved stock here, with Jim's approval. The import already moves an older database's stock on hand into these rows and sets the product's own to 0, as 5.12.8 did, so until this is built the order line's stock question (`products::stock`, which reads the product) does not see imported stock.
