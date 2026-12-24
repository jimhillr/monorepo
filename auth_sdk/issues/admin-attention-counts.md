---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Each product stands on its own"
order: 30
added: 2026-12-24
---

Build the shared Admin area shell and the `attention()` call ([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) item 8). A library gives every product the same Admin inbox layout (Privacy requests, Support requests, Feedback, Access requests) for a person holding the admin role (decision 0006), and a Workers RPC method `attention()` on the product's API Worker that answers counts and dates only, such as `{ privacy: { open, oldest_due }, support: { open }, feedback: { new }, access: { open } }`. Never a name, address or text: a test fails any other field. It has no public route. Mount it in Blue Eel first, with the access-request count it already has, and add the other counts as their inboxes move in.
