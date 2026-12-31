---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Cued MVP / Phase 3: Your own list"
order: 40
added: 2026-12-31
---

Build `cued/worker`, Cued's API Worker in Rust, with its own D1 database through [product_db](../../product_db/README.md): the tables in [the MVP plan](../docs/plans/2026-12-mvp.md#how-it-is-built) as declared tables with committed migrations, people referred to by account ID only ([account IDs](../../standards/docs/account-ids.md)). It serves the health paths and `/version.json`, keeps the catalog copy from [cued/catalog](../catalog/), with its `Paces` in one place for every copy of the Worker (a search asks the sources, everything else reads our copy; running shows refresh at most once a day), and decides every read and write on the server ([one app per product](../../standards/docs/decisions/0044-one-app-per-product.md)): a list is readable by its owner and their current partner only. Nothing is deployed in this to-do.
