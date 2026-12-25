---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Backups / Phase 3: second seat"
order: 30
added: 2026-12-08
---

Turn on the second seat for backup storage ([vendor register](../vendors.md) row 13). **Overdue:** it was meant to be on before any product kept user data in D1, and several do. Until then the originals and the copies share one Cloudflare account, so losing that account loses both ([decision 0004](../decisions/0004-backups-in-r2-with-a-key-nobody-holds.md), "What this protects against"). Send each nightly copy and its manifest to a second, private S3 store that encrypts at rest and locks objects, with the same days as R2. No key of ours ([secrets decision 0005](../../../secrets/docs/decisions/0005-own-keys-only-where-needed.md)). Price candidates with object lock and a free tier (Backblaze B2, Tigris; both new vendors, so the PR asks Jim to sign one off with each option's cost now, at 5x and at 100x), name the new vendor in the privacy notices before user data goes there, keep the self-hosted FluxCloud store `named` (REL-110), and add its restore path to case G of the [disaster recovery runbook](../runbooks/disaster-recovery.md).
