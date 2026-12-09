---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Backups / Phase 2: drills"
order: 20
added: 2026-11-28
---

Add `.github/workflows/backups-drill.yml`, monthly ([reliability decision 0004](../decisions/0004-backups-in-r2-with-a-key-nobody-holds.md), part 6): it calls `POST /drill` on the `jimhillr-backups` Worker with a CI OIDC token. The Worker, not the runner, fetches the newest export of each database from R2, decrypts it with the identity bound from Secrets Store, loads it into the scratch D1 `jimhillr-backup-drill`, runs `PRAGMA quick_check` and a row count per table, and returns only those numbers. The drill also fails if any object in the bucket is not age ciphertext. A failure opens an incident (operate decision 0001) and an issue file. Record results as the RELY-002 and RELY-003 evals' production evidence. Try `POST /restore` once into a new scratch database and write its exact steps into case B of [disaster-recovery.md](../runbooks/disaster-recovery.md).
