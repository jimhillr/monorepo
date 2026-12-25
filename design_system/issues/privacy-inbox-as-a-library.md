---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Each product stands on its own"
order: 40
added: 2026-12-24
---

Turn `privacy_inbox` into a library a product's own API Worker mounts ([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) item 4, changing [decision 0005](../docs/decisions/0005-privacy-inbox.md) items 1, 5 and 8). The door checks, store, automatic answer and sweep stay as built; the messages go in the product's own database through `product_db`, the answer carries the product's name and its `[rights]` buttons, and open requests list in the product's Admin inbox ([`access`](../../access/README.md)) with **Answered** and **Spam**. Count them as `privacy: { open, oldest_due }` in the product's `attention()`, so pane's Products strip shows how many and turns red when one is late, and take the product's requests off pane's **privacy@ requests** list. Blue Eel first, on the address the [mail spike](../../infra/issues/product-mail-address-spike.md) proves. The shared Worker keeps only `privacy@jimhillr.com`, for the account and the jimhillr site. Then update PRIV-501, `standards/docs/email.md` and the privacy line in `AGENTS.md`. Tell the thread that owns risk decision 0005 before starting, so lanes and the 28-day clock land once.
