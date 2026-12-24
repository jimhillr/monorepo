---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Each product stands on its own"
order: 20
added: 2026-12-24
---

Give every other product its identity file, `docs/product.toml` ([format](../docs/product-identity.md), [decision 0055](../docs/decisions/0055-each-product-stands-on-its-own.md) item 2). The format, its reader in `jimhillr_model`, the check (ISO-006 to ISO-009) and Blue Eel's file are built. `chores isolation` names the products still without one (ISO-006): Bear Down, Cahokia, Controlled Chaos and Cookbook on 2026-12-24. Follow "Adding a product's file", one PR per product. Blue Eel's own lines move in [blue-eel-reads-its-identity-file](../../sparkhill/issues/blue-eel-reads-its-identity-file.md), and the hosts outside the products in [hosts-from-product-files](../../infra/issues/hosts-from-product-files.md). When every product has the file, make ISO-006 to ISO-009 errors in the audit, apart from the other `chores isolation` warnings, and delete this file.
