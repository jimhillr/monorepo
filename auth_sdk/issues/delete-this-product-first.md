---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Each product stands on its own"
order: 50
added: 2026-12-24
---

Make delete start with this product ([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) item 4.4, changing PRIV-201 to PRIV-203 and [decision 0008](../docs/decisions/0008-delete-my-account.md)). The button reads **Delete my <product> account** and soft-deletes only that product's data. The account service asks every registered product whether it holds anything for the person. If none does, the confirm screen says the sign-in is deleted too and the Auth0 user goes last, as today. If others do, the sign-in stays and the screen offers **Delete everything in every jimhillr app instead**, which is today's path. Keep the 90 days to undo, **Erase now instead** and the export offer. Persona tests cover both cases. Update `standards/docs/privacy-promises.md` and each product's privacy page words in the same PR.
