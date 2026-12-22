---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Backups / Phase 1: encrypted Cloudflare exports"
order: 10
added: 2026-11-28
---

**Changed by [secrets decision 0005](../../../secrets/docs/decisions/0005-own-keys-only-where-needed.md) (once it lands): don't encrypt with age; rely on each store's own encryption and TLS, and write a plain manifest beside each export (database, time, row count per table, SHA-256 of the file) to every store. The "never upload an unencrypted file" test becomes "never upload to a store that doesn't encrypt at rest or isn't private".** Once [phase 0](backups-phase-0-key-and-bucket.md) has made the bucket, the key and `reliability/keys/backups.age.pub`, add `.github/workflows/backups-nightly.yml` ([reliability decision 0004](../decisions/0004-backups-in-r2-with-a-key-nobody-holds.md), part 5): `wrangler d1 export` every D1 database bound in a `wrangler.toml` (today `jimhillr-tofu-state`), compress each with zstd, encrypt it with age to the post-quantum recipient, and put it in R2 `jimhillr-backups` as `daily/<db>/<date>.sql.zst.age` (and under `weekly/` on Sundays) with the put-only token `jimhillr-backups-put`. The job never holds the identity. Never upload an unencrypted file; add a test that the job refuses to. Write the job so the same command runs from GitLab CI if GitHub is gone, and so the upload uses only the plain S3 `PutObject` call over a list of stores (endpoint, bucket, put-only token, age recipient), encrypting each export once to every listed recipient (decision 0004, amendment of 2026-12-09), so the second seat is config, not code. Do it through a `chores backup` command (Rust, no new .sh), with the RELY-002 and RELY-003 evals and an alert when no new object appears in 26 hours. Update reliability/docs/cost.toml, its threat.toml and the user guide, and the inventory rows.
