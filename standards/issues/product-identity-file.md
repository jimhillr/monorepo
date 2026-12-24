---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Each product stands on its own"
order: 20
added: 2026-12-24
---

Give each product one identity file, `docs/product.toml` ([decision 0055](../docs/decisions/0055-each-product-stands-on-its-own.md) item 2): display name, site host, API host, mail domain, public addresses, sender name, theme and operator line. Write the format into a new `standards/docs/product-identity.md`, read it in `jimhillr_model`, and start with Blue Eel: its app, API Worker, evals, `infra`'s hosts in `zones.rs` and `sponsor/apps.toml` take the host and addresses from the file at build time. Then add a rule to `chores isolation` that fails a product whose own files (outside docs, issues and tests) write out its host or a `@jimhillr.com` address anywhere else; today Blue Eel's host is in about 40 files. Keep it a warning, with a baseline that only shrinks, until every product has the file. Split by product if it grows past one PR.
