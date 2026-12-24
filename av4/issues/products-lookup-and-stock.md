---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 40
added: 2026-12-24
---

Port the product rules (AVF-070 to AVF-073) into `av4_core`: look a catalog number up in this campaign and then the baseline catalog (as typed, without its dash, with a dash added), offer a lower price from up to three past campaigns, take items sold from stock off the quantity on hand, the baseline price option, and importing a product file into a campaign's catalog. The original is in `Av4_Order.frm` (lookup), `Av4_Products.frm` and `Av4_Utilities.frm` (import). Decide with Jim what file format the new import reads. Saving an order also updates the product list (AVF-055). The old database compared text without regard to case; lookups by number and description must too.
