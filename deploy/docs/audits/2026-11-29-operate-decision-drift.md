- Actor: operate
- Audit: decision-drift
- Target: deploy

# Operate actor: decision drift of deploy

The accepted decisions in `deploy/docs/decisions/` (only
[0001](../decisions/0001-deploy-domain.md)), with its
[plan](../plans/2026-11-multi-forge-deploys.md), roadmap, runbook, user
guide and issues, checked against `main` at `b80444a` (2026-11-29 15:40
UTC) through the operate lens: deploys, rollbacks, monitoring, backups
and incidents.

## Since last look

First run of the operate actor, so there is no earlier report. Deploy
is in phase 0: nothing of `jimhillr-deploy` is built, which is expected.
The drift found is in what the docs say works today, in interim
stopgaps that would repeat old bugs, and in the parts of the repo that
moved since the decision was written (the secrets broker, the gate
Worker, preview deploys).

## Scope

- Read in full: decision 0001, the plan (sections 1 to 11), roadmap,
  mission, README, CONTRIBUTING, user guide, break-glass runbook,
  `docs/project.toml` and the 14 issue files.
- Checked against: `.github/workflows/push-main.yml`,
  `mise-projects.yml`, `nightly-cd.yml`, `infra-apply.yml`,
  `infra-drift.yml`, `infra-mint.yml`, `tofu-state-deploy.yml`,
  `pane-redeploy.yml`; `standards/scripts/deploy-check.sh`;
  `forge/ci/gitlab/*.yml`; `tofu_state/src/backend.rs`, `README.md`,
  `mise.toml`; `secrets/service/wrangler.toml`, `forge/merger/wrangler.toml`
  and every `DEPLOY_URL`; `infra/src/stacks/*.rs` (`prevent_destroy`);
  `chores/src/` (for the `chores deploy` commands); standards decision
  0001, `standards/docs/mise.md`, `planes.md`, `glossary.md`, `cost.md`,
  `repo-health.md`.

## Findings

| # | Decision point | Kind of drift | Which should change |
| --- | --- | --- | --- |
| 1 | user guide, runbook | Described as built, not built | the docs |
| 2 | plan section 1, 5.7.4 | Built differently: the group drops runs | the workflows and the plan |
| 3 | plan section 9, phase 1 | Planned fix repeats a known bug | the issue and plan |
| 4 | plan section 1 race 3 | Gap with no issue until phase 2 | add an interim pin |
| 5 | 0001 point 7, 5.10 | Contradicted by the phase order | the plan |
| 6 | 0001 point 9 vs standards 0001 point 1 | Two decisions conflict | an amendment |
| 7 | standards 0001 points 1, 8 | Superseded, not marked | standards 0001 |
| 8 | plan 5.2, 5.7.6, 5.12 | Repo moved on | the plan |
| 9 | project files | Repo rules not met | the project files |

1. **The user guide and runbook describe deploys that don't exist.**
   `docs/user/README.md` says a failed smoke test rolls back, pins and
   pages Jim, and offers `chores deploy rollback`, `unpin`, `freeze`
   and `unfreeze`. The runbook's steps 1, 4 and 5 use `chores deploy
   freeze`, `DEPLOY_BREAK_GLASS=1` and `chores deploy
   record-break-glass`. `chores/src/` has no deploy module, no
   workflow reads `DEPLOY_BREAK_GLASS`, and today a failed cd eval
   only turns Push Main CI/CD red (`mise-projects.yml`, "cd evals"
   step comment). Only the runbook's last line says so. In an incident
   these are the first pages Jim opens.
   Issue: [user-guide-describes-unbuilt-deploys](../../issues/user-guide-describes-unbuilt-deploys.md).
2. **The shared `infra` concurrency group can silently drop an infra
   apply.** Four workflows share a workflow-level `concurrency: infra`
   group. GitHub keeps one pending run per group and cancels the older
   pending run when another queues; `push-main.yml` already removed its
   group for this reason. A Monday drift check, a quarterly mint or a
   `tofu_state` deploy can therefore cancel a pending `infra-apply`,
   most likely while `apply-credentials` waits for Jim's approval and
   holds the group. Drift uses `-lock=false` (`infra/scripts/tofu.sh`,
   line 202) and the plan says it needs no lease, so it doesn't need the
   group at all. The plan's section 1 table presents the group as the
   thing that serializes these runs, without this caveat.
   Issue: [infra-group-cancels-pending-runs](../../issues/infra-group-cancels-pending-runs.md).
3. **The phase 1 stopgap would bring back skipped CI.** The stopgap
   issue puts a per-project concurrency group on the deploy job, but in
   `mise-projects.yml` that job also runs `mise run ci` and the evals,
   so pending CI for a middle commit would be cancelled: the bug
   recorded in `push-main.yml`'s comment.
   Done 2026-12-23: [retro](../retros/2026-12-23-deploys-that-never-had-a-turn.md).
4. **Hand rollbacks don't stick, and nothing covers the gap until
   January.** The plan lists race 3 but only phase 2 fixes it. Nightly
   CD (10:30 UTC) and the next push roll forward. `deploy-check.sh`
   skips only for newer commits, not for a pinned project.
   Issue: [interim-deploy-pins](../../issues/interim-deploy-pins.md).
5. **"Roll back to the previous version" picks the bad build.** Nightly
   CD republishes every site each night (standards decision 0001 point
   8) until the phase 3 reconcile, but auto-rollback lands in phase 2.
   After one night the previous Pages deployment or Workers version is
   the same bad commit rebuilt.
   Issue: [rollback-target-is-recorded-version](../../issues/rollback-target-is-recorded-version.md).
6. **Preview deploys have no owner.** Standards decision 0001 point 1
   and two root issues deploy previews from PR CI with the Cloudflare
   token; deploy decision 0001 point 9 takes that token off every forge
   and section 5.4 doesn't assign previews to deploy or forge.
   Issue: [preview-deploys-have-no-owner](../../issues/preview-deploys-have-no-owner.md).
7. **Standards decision 0001 is amended but doesn't say so.** Its points
   1 (GitHub `production` environment records) and 8 (blind nightly
   redeploys) are replaced by deploy plan sections 7 and 5.9, and
   `standards/docs/mise.md`'s 2026-11-26 row repeats them.
   `nightly-cd.yml` still cites "decision 0001", which is now ambiguous.
   Issue: [mark-standards-0001-amended](../../issues/mark-standards-0001-amended.md).
8. **The targets list misses the secrets broker, and the gate deploys
   itself.** `secrets/service` (with a SQLite Durable Object) and
   `forge/merger` both have `DEPLOY_URL` and deploy through Push Main
   with the app token. Plan 5.12 still says only `tofu_state` has state.
   Issue: [targets-miss-broker-and-gate](../../issues/targets-miss-secrets-and-gate.md).
9. **Project files.** `docs/project.toml` has `tier` and no
   `plane`/`kind`; no `docs/cost.toml` for a design built on a $0 cap;
   issues in `docs/issues/` instead of `issues/`; CONTRIBUTING points
   human tasks at `docs/issues/human/`.
   Issue: [project-metadata-and-cost](../../issues/project-metadata-and-cost.md).

## Smaller notes

- The glossary's "Deploy (domain)" entry says deploy owns "building";
  decision 0001 point 7 and plan 5.5 say CD never builds and deploys
  the merge checks' artifacts. Fix the glossary when finding 7 is done.
- The plan and decision point 8 page Jim "through the monitoring path
  (decision 0023)", which isn't on `main` (it is to move into operate as
  decision 0002). Until then a failed cd eval pages nobody; the daily
  evals-triage workflow is the only follow-up.
- The interim rule (point 10) holds: GitLab's `bootstrap.yml` runs
  nothing on push and `checks.yml` has no deploy jobs, so only GitHub
  Actions deploys, from the mirrored `main`.
- `tofu_state` still matches the plan's "today": locks have no expiry
  and the basic-auth user name is ignored (`backend.rs`); state keeps
  10 versions (`README.md`). Both are tracked by phase 3 issues.
- `infra` already sets `prevent_destroy` on every stack's resources,
  which covers part of the stateful-resource guard (point 11); the plan
  guard rule itself is still open.
- The audit warns on deploy twice: COST-001 (finding 9) and THR-001,
  no `docs/threat.toml`. Deploy will hold the Cloudflare app token, so
  its threat model is due before phase 2; left to the risk actor.
- `mise-projects.yml` reads `DEPLOY_URL` with an inline Python step,
  against the Rust-only rule; `forge/ci/` also has `.py` files. Left to
  the quality actor.

## Already tracked

- Phase 0 to 4 work (leases, events, `targets.toml`, ZDD checks, IaC
  stateful guard, reconcile, tofu dispatch, state fencing, credential
  tier): `deploy/docs/issues/deploy-phase-*.md`.
- Preview deploys and smoke tests on previews:
  `deploy/issues/preview-deploys-preview-task-standards-tasks.md`,
  `deploy/issues/run-smoke-tests-against-pr-preview.md` (finding 6 asks to
  rewrite them, not duplicate them).

## Not checked

- Live Cloudflare state (Workers versions kept, Pages deployment
  retention, what is live now): no credentials, and a decision-drift
  audit reads the repo.
- Recent GitHub Actions run history (for example whether an
  `infra-apply` run was ever cancelled by the group): the GitHub API
  was not queried in this run.
- Deploy decisions 0002 (health endpoints) and 0003 (no Rust builds in
  CI) and operate decision 0001 (incidents): still on open merge
  requests, not on `main`.
