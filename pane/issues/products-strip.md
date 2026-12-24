---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Each product stands on its own"
order: 70
added: 2026-12-24
---

Show a **Products** strip on Today ([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) item 8): one row per product with anything open, what kind and how many, the oldest due date, red when late, and a button that opens that product's Admin inbox. Pane calls each product's `attention()` over a service binding ([admin-attention-counts](../../auth_sdk/issues/admin-attention-counts.md)) and keeps counts only. Remove "privacy@ requests" from Today and Human issues for product mail once a product's inbox has moved; `privacy@jimhillr.com` stays listed until Jim answers question 3 in the decision. The privacy light (pane/issues/privacy-light.md, if it has landed) becomes the strip's red state. Update the user guide.
