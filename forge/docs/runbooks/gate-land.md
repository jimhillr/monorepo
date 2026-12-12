# Give the gate job its GitLab push token

- **Kind:** one-time, then the token renews every 365 days
- **Status:** retired 2026-12-12. The workflow and `chores land` were removed (forge decision 0007 amendment, PR [#1489](https://github.com/jimhillr/monorepo/pull/1489)); [remove the environment and token](../../../standards/docs/runbooks/remove-gate-environment.md). Kept as the record of how the CI fallback was set up.
- **Time:** about 5 minutes, desktop browser
- **Cost:** $0 (a GitLab Free service account token; the job runs on free GitHub Actions minutes, the repository is public)
- **Design:** [Two forges, no primary](../plans/2026-11-two-forges-no-primary.md), phase 4

## What it's for

Every 5 minutes the `Gate Land` workflow (`.github/workflows/gate-land.yml`) asks the gate coordinator for a lease, builds the one squash commit with `chores land` and fast-forwards main on both forges to it, so both forges get the same SHA. GitHub's push token comes with the lease (a 1-hour `jimhillr-gate` App token), so nothing is stored for GitHub. GitLab's push needs a token of the `jimhillr-gate` service account, held only by the GitHub environment `gate`, which only main's workflow may use.

## Why a person

Only the project's Owner can make a service account token and create a protected GitHub environment, and only Jim enters secret values (decision 0010).

## Steps

1. GitLab, `jim.hill.r/monorepo` > **Settings > Service accounts** > `jimhillr-gate` > **Manage access tokens > Add new token**: name `gate-land`, expiry 365 days, scope `write_repository` only. Copy the value.
2. GitLab, `jim.hill.r/monorepo` > **Settings > Repository > Protected branches** > `main`: make sure **Allowed to push and merge** includes `jimhillr-gate` (add it if only roles are listed). Leave **Allowed to force push** off.
3. GitHub, `jimhillr/monorepo` > **Settings > Environments > New environment** named `gate`. Under **Deployment branches and tags** choose **Selected branches and tags** and add `main`. Under **Environment secrets** add `GITLAB_GATE_PUSH_TOKEN` with the value from step 1. Save.

## Where secrets go

The `gate-land` token only as the `gate` environment secret on GitHub. Never in git, a repository secret, OpenTofu state, a chat or a note.

## Verify

Run **Actions > Gate Land > Run workflow** on main. While the coordinator has nothing to hand out it says "No lease to land." and passes. Once the coordinator is live (`COORD_LIVE`), a landed lease's run prints a report whose `forges` lists both `github.com` and `gitlab.com`, and both mains show the same commit.

## Undo

Delete the `gate` environment and revoke the `gate-land` token. The job then fails at its first GitLab push and reports that to the coordinator, which lands nothing more until the mains match again.
