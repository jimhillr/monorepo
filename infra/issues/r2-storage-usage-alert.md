---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Add an R2 storage usage alert to `R2_USAGE_ALERTS` in `src/stacks/billing_alert.rs`, at 1 GB (a tenth of the free 10 GB-month), as the [Turn on R2 runbook](../../standards/docs/runbooks/turn-on-r2.md) step 3 used to ask Jim to make by hand (Jim, 2026-12-19: "Can we do that through IaC instead?"). It waits because Cloudflare does not publish the `product` value for R2 storage or the unit of `limit` for it: the API reference and provider 5.30.0 list no values, `available_alerts` returns `AvailableValues: null` for both, and [cloudflare-docs issue 35095](https://github.com/cloudflare/cloudflare-docs/issues/35095) confirms only `worker_requests`, `d1_rows_written` and `r2_class_a_operations`. An unknown value fails the whole `cloudflare` apply, so never guess. Check on each Cloudflare provider bump and each read of that issue; once the value and unit are known (from Cloudflare docs, the provider docs, or a read-back of a policy that holds it), add the row and its test. Until then the account-wide $5 billing alert and the Billing check's daily `r2_storage_bytes` budget in `standards/docs/free-tiers.md` cover R2 storage.
