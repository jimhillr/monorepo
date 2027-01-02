# The weekly infra drift check

- **Kind:** automatic; a person only approves the Infra Mint run
- **Owner:** operate
- **Cost:** $0 (inside Workers Paid's included Container usage)

## What it does

Every Monday at 15:43 UTC, and when somebody presses **Run now** beside its
light in pane (up to three times a day), the [job runner](../../job_runner/README.md) runs
its `infra-drift` step once for each stack in `infra/out/` (auth0,
cloudflare, github): OpenTofu's refresh-only plan of `main`'s code against
the live settings, reading only. A setting someone changed by hand is drift.
What counts is [infra/plan_rules](../../../infra/plan_rules/README.md), the
same rules Infra Plan uses. The `github` stack also asks GitHub whether
private vulnerability reporting is on, because no OpenTofu resource holds it.

The report is `reports/infra-drift.json` in operate's private bucket, and
pane's Health page shows it as **Infra drift**:

| Light | Means | Do |
| --- | --- | --- |
| Green | No live setting differs | Nothing |
| Red, "live settings differ" | The light names the resources | Put the change into `infra/src/stacks` by PR, or run Infra Apply to set it back |
| Red, "private vulnerability reporting is off" | Nobody can report a hole to us privately | Jim turns it back on ([runbook](../../../standards/docs/runbooks/github-code-security.md)) |
| Red, "couldn't check" | One stack's check broke; the light says why | "isn't set yet" is a missing credential (below); anything else is in the run's log in R2, `runs/<id>/log.txt` |
| Red, no report | It hasn't run for two weeks | Look at the job runner's self-test and deploy |

## Its credentials

All read only. None is typed by a person, in git, in OpenTofu state, in the
image or in a log. They reach the Container in one run's ask, only on
`main`'s newest commit, and are cut out of every log.

| What | Where it lives | How it gets there |
| --- | --- | --- |
| Cloudflare token `jhr-sv-p1-7fmhtn6d`, the same Read permissions as the plans' token | `CLOUDFLARE_INFRA_DRIFT_READ_TOKEN` on the job runner Worker | Infra Mint makes it, and rolls it each quarter |
| Auth0 app `infra-read` | `AUTH0_INFRA_READ_*` on the job runner Worker, and the plans' repository secrets | Infra Mint rotates it in both places together |
| State passphrase | `TOFU_STATE_PASSPHRASE` on the job runner Worker, a copy | Infra Mint copies the repository secret on every run |
| Key of the read-only GitHub App `jimhillr-infra-read` | `GH_INFRA_READ_APP_KEY` and `_ID` on `jimhillr-secrets`, a copy | Infra Mint copies them on every run |
| GitHub token, an hour long, `administration:read` and `metadata:read` | nowhere: made for each run | secret management's `infra_read_token` RPC method |
| The state, still encrypted | nowhere: read for each run | the state Worker's `read_state` RPC method |

The two RPC methods aren't routes: only a Worker bound to them can call them.

**Why the Auth0 app is shared.** [Secrets decision 0006](../../../secrets/docs/decisions/0006-one-key-per-workload-named-after-it.md)
wants one key per workload. Auth0's free plan stops at 10 applications and
we have about 9, so the check uses the app the plans use, with the same
scopes, instead of taking the last place.

**A copy is never made or replaced here.** The state opens with one
passphrase only, and GitHub has no API to make an App key. `mint = "copy"`
in [infra/docs/secrets.toml](../../../infra/docs/secrets.toml) writes the
value the workflow was given and skips one it wasn't given.

## Rotate one

- **Cloudflare or Auth0:** raise the `generation` of `job-runner-infra-drift`
  or `auth0-infra-read` in `infra/docs/secrets.toml` by one, in a PR.
- **GitHub App key:** follow
  [github-app-infra-read.md](../../../standards/docs/runbooks/github-app-infra-read.md),
  then start Infra Mint, which copies the new key.
- **State passphrase:** not yet
  ([to-do](../../../infra/issues/iac-rotate-state-passphrase.md)); any
  Infra Mint run after a change copies the new one.
