---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 91
added: 2026-12-26
---

Repeat an oddity of the original when the [Order entry screen](order-entry-screen.md) is built. When a product is found by typing its description (not by picking it from the list) and it has stock on hand, the original asked the stock question before it filled in the catalog number, so the question read "Product  has 3 on hand." with no number, and the stock was written under whatever number the description list last held, which could be an earlier pick or nothing. `products::stock::take` takes the number to write under as `typed`; the screen must pass what the original passed. Check the exact behavior on the 5.12.8 demo in the side-by-side run first, since that release may have changed it. Found by the [white-box review of 2026-12-26](../docs/reviews/2026-12-26-white-box-review.md).
