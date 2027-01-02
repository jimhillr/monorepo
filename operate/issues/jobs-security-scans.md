---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 30
added: 2026-12-19
---

Move the resource sweep (`resources.sh sweep`), the last job in `all-security-scans.yml`, to the [job engine](../job_engine/README.md) ([plan](../docs/plans/2026-12-off-github-actions.md)), then delete the workflow. The other parts have moved: the secrets scan and private vulnerability reporting to the [job runner](../job_runner/README.md), the live threat check into the engine's `public-surfaces` job.

1. **Claims in Rust.** `chores sweep` already sorts what is live; the list of claims it sorts against still comes from the Python inside `standards/scripts/resources.sh`. Port that first, into a library both can use, and build the claims into the Worker as `public-surfaces` does.
2. **Its own token.** No token the engine holds is enough: the sweep also reads KV, Queues and each zone's DNS. Declare one in `infra/docs/secrets.toml` with only Read on Pages, Workers Scripts, D1, KV, Queues, Zone and DNS. Infra Mint makes it, which needs Jim's approval.
3. **GitHub's part.** Branches, releases and Actions caches need a token on every call ([forge decision 0019](../../forge/docs/decisions/0019-github-inside-its-documented-limits.md)), so read them where the `jimhillr-infra-read` token already is, or ask for a narrower one.
4. **Drift.** The sweep reads the infra drift result; take it from `reports/infra-drift.json` in the same bucket.

Then the "Resource sweep" row in `standards/repo-health.toml` names its report as its `job` instead of the badge, so it gets Run now (Jim, 2026-12-29: each check that only has "Run on GitHub" gets Run now), and the human-issues-digest skill reads the report from there. `all-retire-resources.yml` deletes hours before the sweep reads (`retire_resources_workflow_tests.rs`); keep that order.

Done when the sweep runs from the engine and the workflow is deleted.
