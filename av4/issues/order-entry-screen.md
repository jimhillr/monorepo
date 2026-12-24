---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 90
added: 2026-12-24
---

Build Order entry (AVF-101, AVF-103) on the desktop shell: the item grid with product lookup, line discounts, the order's switches and one-time discount, special charge, back order flags and processing, payments, and the totals as they will be saved, all through `av4_core::order`. Ask the "only backordered items" question where the original did (AVF-036). The original is `Av4_Order.frm`. Needs the desktop main window and the product rules. The rules a line starts with and is checked by are AVF-026, 027 and 053 to 059; payments are typed positive and kept negative (AVF-064).
