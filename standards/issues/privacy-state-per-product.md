---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Files that merge"
order: 30
added: 2026-12-30
---

The rules table in [privacy-promises.md](../docs/privacy-promises.md) says in each row's last cell how far each product is ("Blue Eel: met. Others: ..."), so two products finishing the same rule edit one line. It collided 4 times between 2026-12-15 and 2026-12-30 ([survey](../../forge/docs/research/2026-12-file-collisions.md)). Move each product's state to that product, next to its `docs/privacy.toml`, and keep only the rule and its enforcer in the table (FTM-103 in [files that merge](../docs/files-that-merge.md)). Read [privacy-promises-check](../../chores/issues/privacy-promises-check.md) first: it may already need the same data. Done when a product meeting a rule changes no file outside its folder.
