---
kind: todo
priority: priority
tags: [agent-generated]
epic: CI minutes
added: 2026-12-24
---

Say what fills GitHub Actions storage, not only how much. Have [all-prune-actions-storage.yml](../../.github/workflows/all-prune-actions-storage.yml) print the cache's and artifacts' totals against their budgets in [limits.toml](../../standards/radar/limits.toml) after each prune (no daily check reads them since 2026-12-29), and the ten biggest groups with their count and bytes: artifacts by name, caches by key without its hashes and by ref (`main` or a PR). On 2026-12-24 a thread could read the totals but not the parts, so it had to infer that failed smoke reports filled the 8.4 GB of artifacts, and it could not see the cache's parts at all. Use the list to finish the cache: it was 11.6 GB against 8.6 GB on 2026-12-23, and pull requests stopped saving mise caches and old release caches are pruned since then. If `main`'s own Rust caches are still over, share one cache between projects with the same lockfile, or stop caching the projects that build in under a minute cold. Expected saving: at least the 3 GB the cache is over; the list says where. Done when both totals are inside their budgets for a week.
