---
id: HUM-67BQ
added: 2026-12-08
unblocks: encrypted nightly D1 backups (backups phase 0)
runbook: standards/docs/runbooks/turn-on-r2.md
---

## Requirement

Add a payment method to the Cloudflare account, turn on R2 (the free allowance covers us), and set a $1 billing notification. Backups now go to a private R2 bucket with a bucket lock, encrypted to a post-quantum key that only Cloudflare Secrets Store holds (reliability decision 0004), so you keep no key, password-manager entry or paper copy. Nothing else in the backup design needs you except tapping Approve on the Infra Mint run that makes the key.

## Why it can't be automated

Cloudflare only turns R2 on after a person adds a payment method in the dashboard, and adding a payment method or a paid subscription is Jim's call alone (cost/AGENTS.md). The bucket, its lock and everything after it are made by the infra stack and Infra Mint.

## Runbook

[Turn on R2 for backups](../../standards/docs/runbooks/turn-on-r2.md)
