---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Each product stands on its own"
order: 35
added: 2026-12-24
---

Count Blue Eel's new feedback in its admin's Inbox and in pane's Products strip ([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) item 8). Feedback keeps no mark for read, so [`attention.rs`](../blue_eel_manage_worker/src/attention.rs) leaves it out and the Inbox lists **Feedback** without a number. Keep when the admin last opened **People's feedback**, count what came after it as `feedback: { new }`, and test that opening the page takes it to 0. Put the mark in the shared [`feedback`](../../feedback/README.md) crates, so every product gets it.
