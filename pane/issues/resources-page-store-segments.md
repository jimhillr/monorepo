---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Resources inventory / Phase 4: more of what exists"
order: 40
added: 2026-12-07
---

Once the shared `jimhillr-store` D1 database lands (pane claims API, [decision 0021](../../standards/docs/decisions/0021-tenant-scoped-product-data.md) tenant-scoped tables), show each project's table segment under the database's row on the [Resources page](../web/src/resources.rs): the tables or prefix each project's migrations create, read from the migrations folders at build time, so a shared database shows who owns what inside it and which export moves each project out.
