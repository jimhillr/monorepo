---
kind: todo
priority: priority
tags: [agent-generated]
epic: CI minutes
added: 2026-12-24
---

Check that GitHub Actions storage stays inside its budgets. On 2026-12-29 the cache held 44 entries, 9.5 GB against 8.6 GB. 22 were mise caches of about 190 MB (4.4 GB), one per project though most held the same tools, and the prune never compared them; 19 were Rust caches (4.8 GB), 1.5 GB of it `sparkhill/blue_eel` alone. Projects with the same tools now share one mise cache, and [all-prune-actions-storage.yml](../../.github/workflows/all-prune-actions-storage.yml) trims to 80% of the budget each day and turns pane's Actions storage light red when it can't.

On 2026-12-30 the first prune left the cache at 6.4 GB, but artifacts were 450 MB against 400 MB. Reports from failed live smoke tests were most of the 312 MB still there hours later (13 reports in two days, from `sparkhill/blue_eel_manage_worker` and `bear_down/cloudflare`), so they now keep 1 day, and the prune names the biggest artifacts too. At least five of those runs ended green: find why their smoke tests fail and the deploy passes.

Left: read a week of runs, one of them after the Sunday Nightly CI, which saves a Rust cache for every project. If the daily trim keeps deleting caches used that day, cut the biggest first: see what `sparkhill/blue_eel`'s 1.5 GB holds. Done when both totals are inside their budgets for a week.
