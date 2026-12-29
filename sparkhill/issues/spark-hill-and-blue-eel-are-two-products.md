---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Each product stands on its own
order: 24
added: 2026-12-24
---

Settle that this folder holds two products. Spark Hill (a reading tutor's website, `sparkhill.jimhillr.com`) and Blue Eel (the letter tracing app) share one `docs/project.toml`, `docs/public.toml`, isolation guide and deploy phase, and an identity file is one per project: the one here ([product.toml](../docs/product.toml)) is Blue Eel's, so nothing records Spark Hill's name, host or contact and the new check doesn't scan for them (`website/src/site.rs`, `cloudflare/mise.toml`). [decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) calls each product its own entity, and moving Blue Eel out today means splitting this folder by hand. Ask Jim to choose. Recommended, $0: Blue Eel gets a top-level folder of its own as a pure move, with live names and IDs unchanged, when no open branch touches it; `tracing/` goes with it (the website no longer uses it, though `docs/isolation.md` says it does). Cheaper for now: let a project hold more than one identity file and scan each. Do it before the [move drill](blue-eel-move-drill.md), which would otherwise prove a move of half a folder. Found by the planes actor's decision-drift audit, 2026-12-24.
