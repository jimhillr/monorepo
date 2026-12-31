---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 30
added: 2026-12-19
---

Move what is left of `all-security-scans.yml` to the job engine ([plan](../docs/plans/2026-12-off-github-actions.md)), then delete the workflow. The secrets scan of all of history moved to the [job runner](../job_runner/README.md) on 2026-12-30, with its own light and Run now. Left, all plain HTTP reads:

1. **Private vulnerability reporting is on.** One public call to GitHub's API, no token while the repository is public. Smallest, so first.
2. **The resource sweep** (`resources.sh sweep`). `chores sweep` already sorts what is live in Rust; the list of claims it sorts against still comes from the Python inside `standards/scripts/resources.sh`, so that part becomes Rust first.
3. **The live threat check** (`threat-live.sh`), from the sweep's listing instead of its own ([to-do](../../infra/issues/resource-cleanup-phase-1-threat-live-reads-sweep.md)).

The last two need a read-only Cloudflare token on the engine: check whether the ones it holds for public surfaces and free tiers are enough before asking for another. Then the "Live threats" row in `standards/repo-health.toml` names their reports as its `job` instead of the badge, so its light shows the worst of them and gets Run now (Jim, 2026-12-29: each check that only has "Run on GitHub" gets Run now). `all-retire-resources.yml` deletes hours before the sweep reads (`retire_resources_workflow_tests.rs`); keep that order.

Done when every part runs from the engine and the workflow is deleted.
