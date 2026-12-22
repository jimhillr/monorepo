---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Big files in LFS (forge decision 0021)"
order: 80
added: 2026-12-22
---

Back up the LFS bucket and stand up the second SaaS seat ([forge decision 0021](../docs/decisions/0021-big-files-in-lfs-on-our-own-store.md) points 6 and 9). The store is the only copy of LFS bytes, so: a nightly deterministic job (our job engine, not an agent) copies objects new since the last run to Backblaze B2 through the `forge/lfs` S3 backend and checks their hashes; a pane switch picks the seat the Worker serves from; a restore drill fetches every object on main from the second seat. Opening a Backblaze account is a human task with a runbook (only if IaC can't do it). Fold into [reliability decision 0004](../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md)'s backup inventory. Done when the drill passes and pane shows which seat is live.
