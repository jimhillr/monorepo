---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 31
added: 2026-12-19
---

Finish moving `infra-drift.yml` (weekly OpenTofu drift check) to the job engine ([plan](../docs/plans/2026-12-off-github-actions.md)). The job runner's `infra-drift` step is built ([runbook](../docs/runbooks/infra-drift.md)) and runs every Monday at 15:43 UTC beside the workflow. It needs its credentials first: approve the Infra Mint run that the change to `infra/docs/secrets.toml` starts.

Once pane's **Infra drift (our runner)** light and the workflow agree on one Monday, in one PR:

1. Delete `.github/workflows/infra-drift.yml`, `drift` and `github_rulesets_edited` in `infra/scripts/tofu.sh` with their tests, and `infra drift` in `infra/src/main.rs`. If `tofu.sh` still builds with cargo for drift only ([#2270](https://github.com/jimhillr/monorepo/pull/2270)), delete that branch of its `infra()` function, the comment about it, the stub cargo in `infra/tests/tofu_sh.test.sh` and the sentence in `infra/README.md` too.
2. In `standards/repo-health.toml`, drop the row with the badge and give its name and place to the job's row, then run `chores repo-health --write`.
3. Read drift for the resource inventory (`standards/scripts/resources.sh`, `chores/src/sweep.rs`) from `reports/infra-drift.json` instead of the workflow's runs.
4. Take the workflow out of the lists that name it (`git grep infra-drift.yml`).

This replaces the forge-runner dispatch in [deploy phase 3 tofu dispatch](../../deploy/docs/issues/deploy-phase-3-tofu-dispatch.md) for drift; its plan and apply can use the same OpenTofu step (`operate/job_runner/src/tofu.rs`). Done when the weekly drift report comes from the engine and the workflow is deleted.
