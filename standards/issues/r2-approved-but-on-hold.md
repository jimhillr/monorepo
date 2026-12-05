---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

R2 is approved in forge's issues but still on hold everywhere the cost check reads. forge/docs/issues/forge-phase-0-r2-locked-backups.md says "Jim approved R2 in place of the GitLab registry backup on 2026-11-28" and forge-phase-1-downloads-to-r2.md says "Jim said yes on 2026-11-28", but radar.json keeps Cloudflare R2 in Hold with budget 0, limits.toml says "don't enable R2 without a decision record", accepted forge decision 0002 says the offline copy has "no R2 because R2 bills", and the human task forge/docs/issues/human/r2-enable-and-billing-alert.md asks Jim to add a payment method, which the free-tiers rule in AGENTS.md forbids without an exception. Write the decision record for R2 (cost at Now, 5x and 100x against the 10 GB, 1M Class A and 10M Class B free allowances, the $1 billing alert as the cap, and the payment-method exception for Jim to accept), then move R2's ring and budget in the radar and amend decision 0002, before the human task is worked. Found by the cost actor's cost-drift audit of forge ([report](../../forge/docs/audits/2026-11-29-cost-cost-drift.md)).
