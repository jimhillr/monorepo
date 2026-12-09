---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Backups / Phase 3: second seat"
order: 30
added: 2026-12-08
---

Turn on the second seat for backup storage ([vendor register](../vendors.md) row 13) before any product writes user data to D1 (standards decision 0021): until then the originals, the R2 backups and the key share one Cloudflare account, so losing that account loses all three ([reliability decision 0004](../decisions/0004-backups-in-r2-with-a-key-nobody-holds.md), "What this protects against"). Design: encrypt each export to two age post-quantum recipients, Cloudflare's and the second seat's, and upload it to both stores; each seat's identity lives only in that seat's own secret store, so no key exists in two places. Price SaaS B candidates with object lock and a free tier (Backblaze B2, Tigris; both new vendors, so the PR asks Jim to sign one off with each option's cost now, at 5x and 100x), keep the self-hosted FluxCloud S3 store `named` (REL-110), and add the second seat's restore path to case G of the disaster recovery runbook.
