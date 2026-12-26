---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 173
added: 2026-12-26
---

Turn each data step of a plan ([`parity/src/plan.rs`](../parity/src/plan.rs): add, change and delete customers, products, orders, payments, stock and expenses, set a tax rate) into the keys a person would type on that screen of release 5.12.8, using the field order from the window map ([parity-map-every-window.md](parity-map-every-window.md)). Keys, not mouse places, so the same step plays on version 6. Amounts are typed the way the screen takes them. Where a made-up value is refused by a screen (text longer than the field, a quantity below zero), the refusal is the result: the message box is written down and the step goes on. Until this is done a real driver answers every data step with "could not".
