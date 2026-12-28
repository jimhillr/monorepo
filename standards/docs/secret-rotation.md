# Secret rotation plan

Jim (2026-11-27): "For any long lived tokens we need to create a rotation
plan." This page covers every long-lived secret the repo uses: how often it
is rotated, who or what rotates it, and what reminds them. Values are never
written here, only names and places (AGENTS.md, "No secrets in git or
state").

## Rules

- **Automation first.** A secret that the Infra Mint workflow makes is
  rotated by Infra Mint. Each quarter a scheduled run remakes the
  credentials `infra/docs/secrets.toml` marks `rotation = "quarterly"`. To
  remake one sooner (a leak), raise its `generation` there in a PR; Infra
  Mint remakes it once the PR lands. Like every run in `infra-credentials`, it waits
  for Jim's approval, and that approval request is the reminder.
- **Fail closed.** Minted Cloudflare tokens expire 180 days after each mint.
  If a quarterly rotation is missed, the next one still renews them in
  time. If two in a row are missed, they expire and deploys stop rather
  than run on a stale token.
- **A person rotates only what automation can't make.** These are the
  bootstrap credentials and the secrets outside GitHub. Each one has a
  rotation check in `standards/settings.toml`, so the weekly human issues
  digest raises it as a task when it's due. The steps are in
  [rotate-a-secret.md](runbooks/rotate-a-secret.md).
- **On a leak, rotate now.** Whatever the cadence, revoke at the vendor
  first, then rotate everything that secret could make
  ([rotate-a-secret.md](runbooks/rotate-a-secret.md)).
- **A new long-lived secret adds its row here** in the PR that introduces
  it, with a cadence and who rotates it.
- **One key per workload, named after it at the vendor** (Jim,
  2026-12-22, [secrets decision 0006](../../secrets/docs/decisions/0006-one-key-per-workload-named-after-it.md)).
  A row names the key as the vendor shows it (the workload's resource ID)
  and its one user, and when a key is remade, the date and what it
  replaced.

## Every long-lived secret

| Secret | Where | Rotated by | Every | Reminder |
| --- | --- | --- | --- | --- |
| `TOFU_STATE_READ_PASSWORD` | repository | Infra Mint (auto), which redeploys the state Worker | 90 days | scheduled Infra Mint run |
| `TOFU_STATE_WRITE_PASSWORD` | `infra`, `infra-credentials` | Infra Mint (auto), which redeploys the state Worker | 90 days | scheduled Infra Mint run |
| `CLOUDFLARE_API_TOKEN` (`jimhillr-deploy`) | repository | Infra Mint (auto); expires after 180 days | 90 days | scheduled Infra Mint run |
| `CLOUDFLARE_API_TOKEN` (`jimhillr-deploy-<project>`, one per project, [iam decision 0002](../../iam/docs/decisions/0002-deploy-token-per-project.md)) | `deploy-<project>` | Infra Mint (auto); expires after 180 days | 90 days | scheduled Infra Mint run |
| `CLOUDFLARE_INFRA_READ_TOKEN` | repository | Infra Mint (auto); expires after 180 days | 90 days | scheduled Infra Mint run |
| `CLOUDFLARE_INFRA_APPLY_TOKEN` | `infra` | Infra Mint (auto); expires after 180 days | 90 days | scheduled Infra Mint run |
| `CLOUDFLARE_BILLING_READ_TOKEN` (`jimhillr-billing-read`) | `infra` | Infra Mint (auto); expires after 180 days | 90 days | scheduled Infra Mint run |
| `CLOUDFLARE_USAGE_READ_TOKEN` (`jimhillr-operate-jobs-free-tier-usage`), `CLOUDFLARE_BILLING_READ_TOKEN` (`jimhillr-operate-jobs-billing-check`), `CLOUDFLARE_SURFACES_READ_TOKEN` (`jimhillr-operate-jobs-public-surfaces`), `CLOUDFLARE_RETIRE_TOKEN` (`jimhillr-operate-jobs-retire-resources`): one per job of the job engine ([runbook](../../operate/docs/runbooks/job-engine-credentials.md)) | Worker secrets of `jimhillr-operate-jobs`, never GitHub | Infra Mint (auto); expires after 180 days | 90 days | scheduled Infra Mint run |
| `CLOUDFLARE_INFRA_DRIFT_READ_TOKEN` (`jhr-sv-p1-7fmhtn6d`, the weekly infra drift check, [runbook](../../operate/docs/runbooks/infra-drift.md)) | Worker secret of the job runner `jhr-sv-p1-7fmhtn6d`, never GitHub | Infra Mint (auto); expires after 180 days | 90 days | scheduled Infra Mint run |
| `GITHUB_BILLING_READ_TOKEN` (fine-grained, Plan read) | `infra` | Jim, [billing-read-credentials.md](runbooks/billing-read-credentials.md); it expires after a year | 365 days | settings check `rotate-github-billing-read-token` |
| `GITLAB_AGT_TOKEN` (token of the GitLab service account `jimhillr-agt`, Developer, api and write_repository; it replaces `GITLAB_MONOREPO_TOKEN`) | Worker secret on `jimhillr-secrets`, handed to sessions by secret management | Jim, [gitlab-service-accounts.md](../../forge/docs/runbooks/gitlab-service-accounts.md); it expires after 30 days | 30 days | settings check `rotate-gitlab-agt-token` |
| Private keys of the `jimhillr-agt`, `jimhillr-reviewer` and `jimhillr-gate` GitHub Apps, once made | secret management's Secrets Store | Jim, [github-apps.md](../../forge/docs/runbooks/github-apps.md) | 365 days | settings checks `rotate-github-agt-app-key` (secret management's `GITHUB_APP_KEY`), `rotate-github-reviewer-app-key` (the reviewer's `GITHUB_APP_KEY` and its `GITHUB_WEBHOOK_SECRET`) and `rotate-github-gate-app-key` (the merger's `GITHUB_GATE_APP_KEY`) |
| `GITHUB_WEBHOOK_SECRET` (the `jimhillr-gate` App's webhook secret) | Worker secret on `jimhillr-forge-merger` | Jim, [gate-webhook.md](runbooks/gate-webhook.md); made and pasted into the App and the Worker in one sitting | 365 days | settings check `rotate-gate-webhook-secret` |
| `AUTH0_INFRA_READ_CLIENT_SECRET` (shared by the plans and the weekly drift check: Auth0's free plan stops at 10 applications) | repository, Worker secret of the job runner `jhr-sv-p1-7fmhtn6d` | Infra Mint (auto, Auth0 rotate-secret) | 90 days | scheduled Infra Mint run |
| `AUTH0_INFRA_APPLY_CLIENT_SECRET` | `infra` | Infra Mint (auto, Auth0 rotate-secret) | 90 days | scheduled Infra Mint run |
| `SPARKHILL_AUTHZ_OPEN_KEY` (Blue Eel's sealed-grant opening key, [authz-keys.md](runbooks/authz-keys.md)) | `production` | Infra Mint, once it can reseal every grant in the same run ([infra/issues/authz-rotate-keys.md](../../infra/issues/authz-rotate-keys.md)); until then on a leak only | 365 days | that issue |
| `BEAR_DOWN_TURNSTILE_SECRET_KEY` (Bear Down's Turnstile widget secret, [turnstile-widgets.md](runbooks/turnstile-widgets.md)) | `production`, then the `bear_down/live` Worker secret `TURNSTILE_SECRET_KEY` | Infra Mint (auto), which queues the Worker's redeploy | 90 days | scheduled Infra Mint run |
| `AUTH0_ACCOUNT_CLIENT_SECRET` (the account service's Auth0 app `jhr-sv-p1-aa57ecnj`, `update:users` and `delete:users`, [auth0-account-service.md](runbooks/auth0-account-service.md)) | `production`, then the `auth_sdk/account_worker` Worker secret of the same name | Infra Mint (auto, Auth0 rotate-secret), which queues the Worker's redeploy | 90 days | scheduled Infra Mint run |
| `AUTHZ_BOOTSTRAP_ADMIN` (the owner's email, every app's first admin, [bootstrap-first-admin.md](runbooks/bootstrap-first-admin.md)); it opens nothing without a verified sign-in | `production`, then a Worker secret of each app with `AUTHZ_IN_APP_ADMINS`, or with it in `WORKER_SECRETS` | Infra Mint (auto, once), or Jim with the Infra Bootstrap Admin workflow | not rotated: changed only when someone else should be the owner | none |
| Client secret of the Auth0 app `jimhillr-verify-email` (`update:users` only, [auth0-verify-email.md](runbooks/auth0-verify-email.md)) | only the Auth0 Flows vault connection `jimhillr-verify-email`: no GitHub secret | Infra Mint (auto, Auth0 rotate-secret, then the connection updated in the same run) | 90 days | scheduled Infra Mint run |
| `GH_INFRA_CREDENTIALS_APP_KEY` (GitHub App private key) | `infra-credentials` | Jim, [github-app-infra.md](runbooks/github-app-infra.md) | 180 days | settings check `rotate-github-app-infra-key` |
| `GH_INFRA_READ_APP_KEY` (read-only GitHub App private key) | repository; a copy on the Worker `jimhillr-secrets`, which Infra Mint writes again on every run | Jim, [github-app-infra-read.md](runbooks/github-app-infra-read.md), then an Infra Mint run | 365 days | settings check `rotate-github-app-infra-read-key` |
| `AGENT_KEY` (secret management) and `JIMHILLR_AGENT_KEY` (the same value, in the Claude cloud environment) | Worker `jimhillr-secrets`, cloud environment | Jim, [github-apps.md](../../forge/docs/runbooks/github-apps.md); it opens nothing at a vendor by itself, so it is rotated on a leak or yearly | 365 days | settings check `rotate-broker-agent-key` |
| `AUTH0_INFRA_CREDENTIALS_CLIENT_SECRET` (bootstrap) | `infra-credentials` | Jim, [infra-credentials-environment.md](runbooks/infra-credentials-environment.md) | 180 days | settings check `rotate-auth0-infra-credentials` |
| `CLOUDFLARE_INFRA_CREDENTIALS_TOKEN` (bootstrap) | `infra-credentials` | Jim, the same runbook; set a 200-day expiry on it when you make it | 180 days | settings check `rotate-cloudflare-infra-credentials` |
| `TOFU_STATE_PASSPHRASE` | repository; a copy on the job runner Worker `jhr-sv-p1-7fmhtn6d`, which Infra Mint writes again on every run | not rotated yet: changing it needs state re-encrypted first (`infra/issues/iac-rotate-state-passphrase.md`) | on a leak only, until that issue lands | none |
| `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD` | repository | not rotated: a new key can't update an installed APK, so testers would have to reinstall | on a leak only | none |
| `RAPIDAPI_KEY` (homer) | Jim's shell, not GitHub | Jim, [rapidapi-zillow.md](runbooks/rapidapi-zillow.md) | 365 days | settings check `rotate-rapidapi-key` |
| `POSTHOG_PERSONAL_API_KEY` | repository, once made | Jim, [posthog-sign-up.md](runbooks/posthog-sign-up.md) | 180 days | settings check, added in the PR that first uses it |
| `POSTHOG_BILLING_READ_KEY` | `infra`, once made | Jim, [posthog-sign-up.md](runbooks/posthog-sign-up.md) | 180 days | settings check `rotate-posthog-billing-read-key` |
| `STRIPE_PORTAL_KEY` (Stripe restricted key: Checkout Sessions write only) | Worker secret on `jimhillr-sponsor`, only there | Jim, [make-stripe-restricted-keys.md](runbooks/make-stripe-restricted-keys.md) (Roll key) | 365 days | settings check `rotate-stripe-keys` |
| `STRIPE_LEDGER_READ_KEY` (Stripe restricted key: Charges, Balance, Disputes and Invoices read), once made | the money run's holder, named when it is made | Jim, the same runbook | 365 days | settings check `rotate-stripe-keys` |
| `STRIPE_INFRA_READ_KEY`, `STRIPE_INFRA_APPLY_KEY` (Stripe restricted keys: Products and Prices read, and write), once made | the `stripe` stack's holder, named when it is made | Jim, the same runbook | 365 days | settings check `rotate-stripe-keys` |
| `MERGE_TOKEN` (GitLab project access token `forge-gate-merge`, Maintainer, api) | Worker `jimhillr-forge-merger` | Jim, [forge-merger-token.md](../../forge/docs/runbooks/forge-merger-token.md); it expires after 365 days | 365 days | settings check `rotate-forge-merge-token` |
| `GATE_COMMIT_SIGNING_KEY` (the merge gate's Ed25519 commit signing key, [forge decision 0022](../../forge/docs/decisions/0022-gate-signs-with-one-ssh-key.md)) | Worker secret on `jimhillr-forge-merger`, only there | Infra Mint (auto) when its generation goes up; Jim adds each new public key ([gate-commit-signing.md](runbooks/gate-commit-signing.md)) | 365 days | settings check `rotate-gate-commit-signing-key` |
| `BALLDONTLIE_API_KEY` (BALLDONTLIE free plan, Bear Down's live scores; the key is named `jhr-sv-p1-q190wfq5` at BALLDONTLIE, made 2026-12-22 for the move to `api.bear-down`, replacing the first Worker's key, which Jim revoked) | Worker secret on Bear Down's live Worker `jhr-sv-p1-q190wfq5`, its only user | Jim, [add-balldontlie-key.md](runbooks/add-balldontlie-key.md) | 365 days | settings check `balldontlie-api-key` |

These aren't secrets, or aren't ours to rotate:

- `CLOUDFLARE_ACCOUNT_ID`, `TOFU_STATE_ORIGIN`, `GH_INFRA_CREDENTIALS_APP_ID` and `GH_INFRA_READ_APP_ID` are identifiers, not secrets.
- `GITHUB_TOKEN` and the GitHub App installation tokens last an hour at most.
- The Auth0 domain and client IDs are public.
- The Claude GitHub App and the claude.ai connectors are signed in and renewed by their own platforms. Their settings checks already cover them.

## The quarterly run

On the 1st of January, April, July and October at 14:23 UTC (9:23 AM New
York), **Infra Mint** starts with `rotate` = `auto` and waits for Jim's
approval in `infra-credentials`. Once he approves, it:

1. Generates new state passwords and queues **Deploy tofu_state**, which
   copies them into the Worker. That deploy queues behind the mint in the
   `infra` concurrency group, so no plan or apply runs between the two.
2. Rolls each minted Cloudflare token, renews its 180-day expiry, and
   writes the new value straight into its GitHub secret.
3. Rotates the Auth0 `infra-read` and `infra-apply` client secrets and
   writes them the same way.

A workflow that started before the roll and uses the old token, such as a
Pages deploy, fails once; re-running it fixes it. GitHub lets an approval
wait for up to 30 days. If the run times out, Jim can start Infra Mint by
hand with `rotate` = `auto`.

## Cost

$0 in money:
- Cloudflare tokens, GitHub secrets and GitHub Apps are free.
- Each quarterly run uses one Auth0 Machine to Machine token out of the
  free 1,000 a month, so 4 a year.
- The run and the Worker redeploy add a few Actions minutes a quarter.
- Building this was a small change to Infra Mint, roughly $1 of the $25
  monthly Claude Code budget.

Jim's time is about 1 minute a quarter to approve, plus about 15 minutes
twice a year for the three bootstrap credentials, and once a year for the
RapidAPI key.
