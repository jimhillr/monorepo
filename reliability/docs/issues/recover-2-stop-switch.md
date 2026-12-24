---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Recover broken data"
order: 20
added: 2026-12-24
---

[reliability decision 0005](../decisions/0005-recover-a-product-whose-data-is-broken.md) item 2. Give every product Worker a stop switch (`open`, `read-only`, `closed`) kept outside its database, read through a shared-plane library with a one-minute cache, obeyed by request handlers, scheduled jobs and queue consumers, and failing open when it can't be read. Jim sets it on a pane page behind an approval; each change is recorded and sent to the event hub. `closed` serves a plain page from design_system and keeps the status endpoints answering. Start with Blue Eel, replacing its `RESTORING` variable, then one to-do per product. Done when Blue Eel refuses writes within a minute of the switch, with no deploy, and serves normally when the switch's store is unreachable.
