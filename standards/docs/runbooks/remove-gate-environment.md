# Remove the gate environment and its GitLab push token

- **Kind:** one-time
- **Status:** done 2026-12-12 (HUM-4TSB). Jim deleted the `gate` environment; GitLab listed no `gate-land` token by then, only the `jimhillr-gate` token the merger Worker uses, which stays.
- **Time:** about 5 minutes, desktop browser
- **Cost:** $0

## What it's for

The `Gate Land` workflow used to land changes from GitHub Actions with `chores land`, holding a GitLab token that can push GitLab's main in the GitHub environment `gate` ([the old runbook](../../../forge/docs/runbooks/gate-land.md)). Since forge decision 0007 the merger Worker on Cloudflare lands every change itself, so the workflow and `chores land` were removed (PR [#1489](https://github.com/jimhillr/monorepo/pull/1489), the forge decision 0007 amendment). The environment and the token are now unused credentials that can still write main, so they go too.

## Why a person

Only the repository owner can delete a GitHub environment, only a GitLab Owner can revoke a service account token, and agents never change credentials (decision 0010).

## Before you start

- Signed in to GitHub as the owner of `jimhillr/monorepo`, and to GitLab as an Owner of `jim.hill.r/monorepo`.
- PR #1489 has landed, so no workflow names the `gate` environment.

## Steps

1. GitHub, `jimhillr/monorepo` > **Settings > Environments** > `gate` > **Delete environment**, and confirm. That deletes its secret `GITLAB_GATE_PUSH_TOKEN` with it.
2. GitLab, `jim.hill.r/monorepo` > **Settings > Service accounts** > `jimhillr-gate` > **Manage access tokens**: **Revoke** the `gate-land` token. Leave the service account and any other token it has: the merger Worker may use them.
3. Tell any thread "HUM-4TSB done" so an agent deletes the task file.

## Where secrets go

None. This only deletes a secret.

## Verify

- **Settings > Environments** on GitHub no longer lists `gate`.
- The `jimhillr-gate` token list on GitLab no longer shows `gate-land` as active.
- The next change after this lands on both forges as usual (the gate's landing doesn't use either).

## Undo or rotate

Nothing to undo in normal use. If the CI fallback were ever brought back, it would need a new decision and a fresh token made through [the old runbook](../../../forge/docs/runbooks/gate-land.md).
