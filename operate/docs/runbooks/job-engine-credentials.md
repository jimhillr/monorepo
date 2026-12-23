# Job engine credentials

- **Kind:** automatic; a person only approves the Infra Mint run
- **Owner:** operate
- **Cost:** $0 (Cloudflare tokens are free)

## What they are

Each scheduled job on the job engine Worker `jimhillr-operate-jobs`
([decision 0003](../decisions/0003-job-engine.md)) that calls Cloudflare
holds its own token, one per job ([secrets decision 0006](../../../secrets/docs/decisions/0006-one-key-per-workload-named-after-it.md)),
declared in [infra/docs/secrets.toml](../../../infra/docs/secrets.toml)
with `level = "job"` and `targets = ["worker:jimhillr-operate-jobs"]`:

| Job | Worker secret | Name at Cloudflare | Permissions |
| --- | --- | --- | --- |
| free-tier-usage | `CLOUDFLARE_USAGE_READ_TOKEN` | `jimhillr-operate-jobs-free-tier-usage` | Account Settings, Pages, Workers Scripts, D1, R2 and Account Analytics, all Read |
| billing-check | `CLOUDFLARE_BILLING_READ_TOKEN` | `jimhillr-operate-jobs-billing-check` | Account Settings Read, Billing Read |
| public-surfaces | `CLOUDFLARE_SURFACES_READ_TOKEN` | `jimhillr-operate-jobs-public-surfaces` | Account Settings, Workers Scripts, Pages and Access: Apps and Policies, all Read |
| retire-resources | `CLOUDFLARE_RETIRE_TOKEN` | `jimhillr-operate-jobs-retire-resources` | Account Settings Read, Pages Write (to delete old deployments) |

Only the retire job can delete anything. Account Settings Read lets a job
find its one account with `GET /accounts`, so the Worker keeps no account
id (`operate/job_engine/src/glue.rs`, `job_cloudflare`).

The billing check's GitHub and PostHog reads (`GITHUB_BILLING_READ_TOKEN`,
`POSTHOG_BILLING_READ_KEY`) are made by a person at those vendors, so
Infra Mint can't write them. Until the
[free-tier-usage to-do](../../issues/jobs-free-tier-usage.md) settles them,
the job's report marks those two vendors "not checked".

## How a token gets to the Worker

Infra Mint (`infra/src/mint/worker_secrets.rs`) writes each value straight
into the Worker's secrets, so it is never a GitHub secret, never in a
deploy and never in a log:

1. A PR changes `infra/docs/secrets.toml` and lands.
2. Infra Mint starts and waits for Jim's approval in `infra-credentials`
   (infra decision 0010).
3. It makes a short-lived token holding Workers Scripts Write (Cloudflare
   can't grant that on one named Worker yet), lists the Worker's secret
   names, makes each missing or due job token with exactly its declared
   permissions, puts it into the Worker, then deletes the short-lived
   token, even when the run fails.

A Worker that isn't deployed yet is skipped, with a row in the run's
summary; run Infra Mint again after its first deploy.

## Rotate or replace one

Raise its `generation` by one in a PR. When it lands and Jim approves the
run, the token is rolled at Cloudflare and the new value goes into the
Worker; the running Worker reads it on its next invocation, with no
redeploy. The scheduled quarterly run rolls all four.

## Check it

- The Infra Mint run's summary lists each secret with "Worker
  `jimhillr-operate-jobs`".
- Cloudflare dashboard > Workers > `jimhillr-operate-jobs` > Settings >
  Variables and Secrets lists the four names as Secrets.
- Each job's next report in R2 (`reports/<job>.json`) has no
  "unset (Infra Mint writes it)" error. For free-tier-usage and
  billing-check, pane's Money page shows the report, and the daily
  "Job engine agrees" job of All Free Tier Usage fails if either token
  can't read.
