# Move the deploy token to the main-only production environment

- **Kind:** one-time
- **Status:** done 2026-12-13 (the github apply ran 2026-12-12; a branch dispatch of All Free Tier Usage was refused `production`)
- **Time:** about 10 minutes, mostly waiting for two runs
- **Cost:** $0. Two Infra runs and one Deploy tofu_state run on GitHub Actions free minutes; minting a Cloudflare token is free.

## What it's for

`CLOUDFLARE_API_TOKEN` (the `jimhillr-deploy` token, which can deploy any Worker or Pages site) was a repository secret, so a workflow run on any branch could read it. Someone who can push a branch could dispatch that branch's copy of Push Main CI/CD with the `guard` job removed and deploy a Worker that leaks secrets ([the 2026-12-05 incident](../../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md)). The fix has two halves that only Jim can approve:

1. The github stack limits the `production` environment to `main` (deployment branch policy `main`, no admin bypass).
2. Infra Mint writes the deploy token into the `production` and `infra` environments and deletes the repository copy.

The workflows already read the token from those environments (every job that reads it runs in `production` or `infra`), so deploys from main keep working throughout. Until both halves are done the hole stays open, and the sponsor live Stripe key stays off.

## Why a person

Both runs are credential changes (decision 0010). Every `github_` resource and every minted secret applies only in `infra-credentials`, after Jim approves the run, and agents never approve a credential change.

## Before you start

- GitHub as `jimhillr`, signed in with a passkey or security key (you are the `infra-credentials` reviewer).
- The PR that adds the `production` environment to infra's github stack has landed on main.

## Steps

1. **Approve the github stack apply.** The landing starts Infra Apply on main. Open the run (Actions > Infra Apply, the newest run on `main`). Its `plan (github)` job summary should show only:
   - `github_repository_environment.production` imported, with `deployment_branch_policy` set to custom branch policies (protected branches off) and `can_admins_bypass` false;
   - `github_repository_environment_deployment_policy.production_main` created with `branch_pattern` `main`.

   If it shows anything else, stop and ask in the thread. Otherwise approve the `apply-credentials (github)` job when GitHub asks.

2. **Run Infra Mint.** Actions > Infra Mint > Run workflow, branch `main`, "what" `cloudflare`, "rotate" empty. Approve the run when GitHub asks. The deploy token is missing from `production` and `infra`, so the run rolls `jimhillr-deploy`, writes the new value to both, and deletes the repository copy. Its summary lists `CLOUDFLARE_API_TOKEN` under `production` and `infra` and a row "deleted the repository copy". It then queues Deploy tofu_state, which needs no approval.

3. **Tell the thread "done".** An agent runs the checks under Verify and deletes the human task.

## Where secrets go

- `CLOUDFLARE_API_TOKEN`: a secret of the `production` and `infra` environments, same value, written by Infra Mint. Never a repository secret again.
- `CLOUDFLARE_ACCOUNT_ID` stays a repository secret: it is not a credential, and PR plans need it.

## Verify

- Settings > Environments > production: Deployment branches shows "Selected branches and tags" with `main` only, and Environment secrets lists `CLOUDFLARE_API_TOKEN`.
- Settings > Secrets and variables > Actions: no `CLOUDFLARE_API_TOKEN` under Repository secrets.
- The Deploy tofu_state run the mint queued is green, and the next Push Main CI/CD on main deploys (its "Check live version.json" step passes).
- A Push Main CI/CD run dispatched on any other branch fails its `ci (<project>)` job before any step, with GitHub's "Branch ... is not allowed to deploy to production" error.

## Undo or rotate

- **Rotate:** the quarterly Infra Mint rotation already remakes `CLOUDFLARE_API_TOKEN`, now into `production` and `infra`.
- **Undo (only if deploys from main break and can't wait for a fix):** land a PR that lists `CLOUDFLARE_API_TOKEN` as `repo` again in `infra/scripts/mint.sh`, then run Infra Mint with "rotate" `CLOUDFLARE_API_TOKEN`. Leave the branch policy in place: it never blocks main.
