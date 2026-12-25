---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 52
added: 2026-12-24
---

Carry a line's lookup marks through saving and opening an order. `av4_core::products::lookup::LineMarks` holds what the old grid kept in hidden columns: the price and page before a lower price was taken, whether one was taken, and whether the price came from the baseline catalog. `order::save` should write them to `entered_unit_price`, `entered_page`, `entered_used_lower_price` and `baseline_price_used_flag`, `order::open` should read them back, and saving should call `products::save::record_line` for each item (AVF-055) with the customer's tax exempt setting and the "override product price" option. The points boxes of AVF-055 belong here too. Original: `Ms_Add_To_Products` and `gSaveOrderRS`.
