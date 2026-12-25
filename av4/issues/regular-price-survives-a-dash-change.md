---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 210
added: 2026-12-24
---

An improvement for after the port is in use. Choosing dashes or no dashes before a product import rewrites every product whose catalog number changes spelling, and the original rewrote it without its regular price, so those products come out with a regular price of 0 until an import or a saved order sets it again. The port does the same on purpose ([products](../docs/legacy/products.md#what-the-port-keeps-on-purpose)). Keep the regular price through the change, with Jim's agreement, and change the AVF-073 test that pins the old behavior.
