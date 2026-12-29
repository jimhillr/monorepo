---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 20
added: 2026-12-19
---

Delete `all-free-tier-usage.yml`: its daily usage and billing checks now also run on the job engine ([operate/job_engine](../job_engine/README.md), [plan](../docs/plans/2026-12-off-github-actions.md)), and pane's Money page shows them.

**Start when** the workflow's "Job engine agrees" job has passed on `main` (`chores creds runs --workflow all-free-tier-usage.yml`). It fails if a job's token is missing or can't read, if a report is over 26 hours old, or if the engine's counts differ from the workflow's own.

Then, in one PR, find a home for what else the workflow does and delete it:

1. **`health`** ([cost/docs/health.md](../../cost/docs/health.md)): run it on the engine after both checks. `cost_model` does no I/O, so embed `standards/money/` and each `docs/cost.toml` at build time (with `affected-by` lines, so a ledger change redeploys the Worker) and teach `cost health` the version-1 billing report. Check first that the suite's runway doesn't depend on merged PRs, which only git history has. If it does, `health` runs on the [job runner](../job_runner/README.md).
2. **`ci-minutes`** measures CI, so it moves to a CI workflow that stays, such as `nightly-coverage.yml`, run daily.
3. **GitHub rows** (repo visibility, Actions cache and artifacts): `all-prune-actions-storage.yml` already keeps the last two small. Drop all three.
4. **GitHub and PostHog billing.** Their keys are made by a person, so Infra Mint can't write them to the Worker, and the engine reports both as "Not checked". Recommended: drop both reads. Both budgets are `free` ([cost/budgets](../../cost/budgets/README.md)); the drop needs a yearly `standards/settings.toml` check that each still has no card, as Cloudflare has. That ends the last PostHog call from a runner ([forge to-do](../../forge/issues/ci-egress-drop-posthog-exception.md)). Ask Jim, since it narrows cost decision 0002.
5. **Light and Run now** (Jim, 2026-12-29: each check that only has "Run on GitHub" gets Run now; this one is next after Licenses, which landed the same day): the workflow's badge goes red on a red row. Give the "Free tiers" row of `standards/repo-health.toml` a light read from the job reports first (a `job` row, with its rule in `pane_model::job_lights`), red when a report is red, has errors or is late. Drop the row's `by_hand` and badge, and the workflow from both lists in `.github/workflows/pane-report.yml`. The two jobs behind it are already in pane's `STARTABLE` (Money page), so the Health page's button starts both and the light takes the worse report.
