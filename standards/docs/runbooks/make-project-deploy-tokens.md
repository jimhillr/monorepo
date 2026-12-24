# Make one Cloudflare deploy token per project

- **Kind:** one-time (then Infra Mint rolls each token every quarter)
- **Status:** done 2026-12-15 (HUM-Z3G2): Jim approved both runs, and [Infra Mint](https://github.com/jimhillr/monorepo/actions/runs/49462973595) made the five Pages-only tokens. The projects that deploy Workers wait for a per-Worker scope at Cloudflare ([issue](../../../iam/issues/deploy-token-activate.md)). Kept for a rebuild
- **Time:** about 10 minutes, most of it waiting for runs
- **Cost:** $0. Cloudflare account tokens and GitHub environments are free;
  two Actions runs of a few minutes each.

## What it's for

Today one account-wide token, `jimhillr-deploy`, deploys every project,
so any project's build could replace secret management, the merger or
another product's Worker, and read their secrets (adversarial review
finding AR-02). [iam decision 0002](../../../iam/docs/decisions/0002-deploy-token-per-project.md)
gives each project its own token, `jimhillr-deploy-<project>`, that
reaches only its own Workers (Workers Editor on each, by name) and, for a
site on Pages, Pages Write. Each lives in the project's own GitHub
environment, `deploy-<project>`, which only `main` may use.

These two runs make the environments and the tokens. Until they have,
every project keeps deploying with the shared token, so nothing breaks
in between.

## Why a person

Both runs are credential changes ([decision 0010](../decisions/0010-credential-second-approval.md)):
they apply only in `infra-credentials` after Jim approves them, and
agents never approve one.

## Before you start

- The PR that adds iam decision 0002 has landed on `main`.
- Signed in to github.com as `jimhillr`, an approver of
  `infra-credentials`.

## Steps

1. **Approve the github stack apply first.** The landing starts Infra
   Apply on `main` (Actions > Infra Apply, the newest run on `main`). Its
   `plan (github)` job summary should only create, for each of the 13
   projects (bear-down, cahokia, controlled-chaos, cookbook,
   design-system, forge, jimhillr, me, pane, secrets, sparkhill, sponsor,
   telemetry):
   - `github_repository_environment.deploy_<project>`, with custom
     branch policies and `can_admins_bypass` false;
   - `github_repository_environment_deployment_policy.deploy_<project>_main`
     with `branch_pattern` `main`.

   If it changes anything else, stop and ask in the thread. Otherwise
   approve `apply-credentials (github)`.
2. **Then approve Infra Mint.** The same landing queued an Infra Mint run
   (Actions > Infra Mint). Approve it only after step 1's apply is green;
   if you approved it earlier, its summary says "skipped ... environment
   doesn't exist yet": run Infra Mint again (Run workflow, branch `main`)
   and approve that run. For each project it makes
   `jimhillr-deploy-<project>`, checks with the new token that its own
   Workers and Pages projects answer and that another project's Worker
   refuses it, and only then stores it as `CLOUDFLARE_API_TOKEN` in
   `deploy-<project>`. A token that fails the check is deleted at once and
   the run fails, naming what was wrong; nothing is stored, and that
   project keeps the shared token.
3. **Tell the thread "done"**, with the Infra Mint run's link. An agent
   reads its summary and opens the PR that sets `active = true` for each
   project the mint made, which moves its deploys over.

## Where secrets go

- `CLOUDFLARE_API_TOKEN` in each `deploy-<project>` environment: that
  project's own token, written by Infra Mint, nowhere else.
- The shared `CLOUDFLARE_API_TOKEN` in `production` and `infra` stays as
  it is until the jobs that aren't a project's deploy move off it
  ([iam/issues/deploy-token-retire-shared.md](../../../iam/issues/deploy-token-retire-shared.md)).

## Verify

- Settings > Environments lists the 13 `deploy-<project>` environments,
  each with Deployment branches "Selected branches and tags", `main`
  only, and one environment secret, `CLOUDFLARE_API_TOKEN`.
- The Infra Mint run's summary has a `CLOUDFLARE_API_TOKEN` row for each
  `deploy-<project>` and no failure.
- dash.cloudflare.com > Manage Account > Account API Tokens lists the 13
  `jimhillr-deploy-<project>` tokens; a Workers project's token shows
  Workers Editor on its named Workers only.
- After the switch PR lands, the next Push Main CI/CD deploys each
  changed project from `deploy-<project>` (the job's environment) and its
  "Check live version.json" step passes.

## Undo or rotate

- To stop using a project's token, set its `active` back to `false` in
  `infra/docs/secrets.toml` in a PR: the deploy job returns to
  `production`'s shared token.
- To replace a leaked or lost token, raise its `generation` by one in a
  PR; Infra Mint rolls it when that lands. Every quarter it is rolled
  anyway.
- To delete one, remove its declaration in a PR, then delete the token in
  Cloudflare and the environment's secret by hand (IaC never deletes,
  decision 0007).
