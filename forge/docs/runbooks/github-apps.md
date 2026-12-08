# Make the three GitHub Apps

- **Kind:** one-time per App, then a key rotation every 365 days
- **Status:** open ([task](../issues/human/github-apps.md))
- **Time:** about 5 minutes per App, desktop browser. App 1 comes first, because it gets agents writing to GitHub.
- **Cost:** $0 (GitHub Apps are free; keys are Worker secrets on Workers Free)
- **Design:** [forge decision 0005](../decisions/0005-machine-identities.md), [plan section 2.1](../plans/2026-11-machine-identities.md#21-github-three-apps)

## What it's for

Agents, the reviewer and the gate write to GitHub as `jimhillr-agt[bot]`, `jimhillr-reviewer[bot]` and `jimhillr-gate[bot]` instead of a user account, so there's no user for GitHub to suspend, and each key can do only one job.

## Why a person

Only the owner of an account can create a GitHub App on it and install it. Each App is a new credential, so it's a credential change under decision 0010.

## Before you start

- Signed in to GitHub as `jimhillr`, on a desktop browser.
- Signed in to the Cloudflare dashboard.
- A password manager open, to make one long random value for step 4 of the first App.

## Order

Make the Apps one at a time, each only once a thread says its holder Worker is deployed:

1. `jimhillr-agt`, held by `jimhillr-secrets` (the broker, `secrets/broker`). This one gets agents writing to GitHub again.
2. `jimhillr-gate`, held by `jimhillr-gate` (`forge/gate`).
3. `jimhillr-reviewer`, held by the reviewer Worker, once it's built.

## App 1: jimhillr-agt

Made 2026-11-29 as `jimhillr-agt-app`, because the suspended `jimhillr-agt` user still holds the name. If you remake it, use that name too.

1. Open [this link](https://github.com/settings/apps/new?name=jimhillr-agt&description=jimhillr+agents%3A+push+claude%2F%2A+branches+and+open+PRs+%28forge+decision+0005%29&url=https%3A%2F%2Fgithub.com%2Fjimhillr%2Fmonorepo&public=false&webhook_active=false&contents=write&pull_requests=write&issues=write&checks=read&statuses=read&actions=read). It fills in the name, the description, "no webhook" and the permissions (Contents, Pull requests and Issues write; Checks, Commit statuses and Actions read). Check that "Only on this account" is selected, then tap **Create GitHub App**.
2. On the App's page, note the **App ID** near the top. Under **Private keys**, tap **Generate a private key**. Your browser downloads a `.pem` file.
3. Tap **Install App > jimhillr > Only select repositories > jimhillr/monorepo > Install**.
4. Cloudflare dashboard > **Workers & Pages > jimhillr-secrets > Settings > Variables and Secrets**. Add three, each of type **Secret**, then **Deploy**:
   - `GITHUB_APP_ID`: the App ID from step 2.
   - `GITHUB_APP_KEY`: open the `.pem` file in a text editor and paste all of it.
   - `AGENT_KEY`: a new random value of 40 or more characters from your password manager. Save it there too, named "jimhillr agent key".
5. Claude project settings > cloud environment: add `JIMHILLR_AGENT_KEY` with the same value as `AGENT_KEY`.
6. Delete the `.pem` file from your downloads, and empty the trash.
7. Tell the thread "agt App made". It starts a fresh session that runs `chores creds setup` and pushes a test branch to both forges.

## App 2: jimhillr-gate

1. Make a random webhook secret in your password manager, named "jimhillr gate webhook secret".
2. Open [this link](https://github.com/settings/apps/new?name=jimhillr-gate&description=jimhillr+merge+gate%3A+posts+jimhillr%2Fgate+and+merges+approved+PRs+%28forge+decision+0005%29&url=https%3A%2F%2Fgithub.com%2Fjimhillr%2Fmonorepo&public=false&webhook_active=true&webhook_url=https%3A%2F%2Fjimhillr-gate.jim-hill-r.workers.dev%2Fv1%2Fwebhooks%2Fgithub&contents=write&pull_requests=write&statuses=write&checks=write&events[]=pull_request&events[]=pull_request_review&events[]=check_suite&events[]=status). It fills in the permissions (Contents, Pull requests, Commit statuses and Checks write), the webhook URL `https://jimhillr-gate.jim-hill-r.workers.dev/v1/webhooks/github` and the events (Pull request, Pull request review, Check suite, Status). Paste the webhook secret into **Webhook secret**, then tap **Create GitHub App**.
3. Generate a private key, as in App 1 step 2, and install the App on `jimhillr/monorepo` only, as in App 1 step 3.
4. Cloudflare dashboard > **Workers & Pages > jimhillr-gate > Settings > Variables and Secrets**: add the secrets `GITHUB_APP_KEY` (the `.pem` text) and `GITHUB_WEBHOOK_SECRET`, then Deploy.
5. Tell the thread the App ID. It isn't secret, and a one-line MR sets it as the gate's `GITHUB_APP_ID` var.
6. Delete the `.pem` file.

## App 3: jimhillr-reviewer

Created as **`jimhillr-reviewer-app`** (App ID **`6036432`**, configured as `GITHUB_APP_ID = "6036432"` in [`forge/reviewer/wrangler.toml`](../../reviewer/wrangler.toml)) and held by the **`jimhillr-forge-reviewer`** Cloudflare Worker (`forge/reviewer`, [forge decision 0008](../decisions/0008-reviewer-runner-and-private-github.md) Option A, 0 new Cron Triggers).

Once `jimhillr-forge-reviewer` is deployed (verify `https://jimhillr-forge-reviewer.jim-hill-r.workers.dev/version.json` matches `main`):

1. Make a random webhook secret in your password manager (40+ characters), named "jimhillr reviewer webhook secret".
2. On the **`jimhillr-reviewer-app`** GitHub App settings page (**General > Webhook**):
   - Check **Active**.
   - Set **Webhook URL** to `https://jimhillr-forge-reviewer.jim-hill-r.workers.dev/v1/webhooks/github`.
   - Paste the webhook secret into **Webhook secret**.
   - Under **Permissions & events > Subscribe to events**, enable **Pull request** (`pull_request`), **Check suite** (`check_suite`), and **Check run** (`check_run`).
   - Confirm permissions are Pull requests (Read & write), Contents (Read-only), Checks (Read-only), Commit statuses (Read-only), and Metadata (Read-only), installed on `jimhillr/monorepo` only, then save.
3. Under **Private keys**, generate a private key (`.pem` download) if one is not already stored.
4. Cloudflare dashboard > **Workers & Pages > jimhillr-forge-reviewer > Settings > Variables and Secrets**: add two secrets (each of type **Secret**), then **Deploy**:
   - `GITHUB_APP_KEY`: the `.pem` private key text.
   - `GITHUB_WEBHOOK_SECRET`: the webhook secret from step 1.
   - *(Optional)* `SWEEP_SECRET`: a separate bearer secret for `POST /v1/sweep` fallback sweeps; when unset, `POST /v1/sweep` accepts `GITHUB_WEBHOOK_SECRET`.
5. Delete the `.pem` file from your downloads and empty the trash.
6. Live approvals are active (`DRY_RUN = "0"` in [`forge/reviewer/wrangler.toml`](../../reviewer/wrangler.toml) since 2026-12-05, [#1185](https://github.com/jimhillr/monorepo/pull/1185)). When testing a rebuild or pausing approvals, temporarily set `DRY_RUN = "1"` (Cloudflare Worker logs show `DRY_RUN would approve ...` or `skip (...)` without posting approvals), verify clean webhook deliveries, then flip back to `DRY_RUN = "0"`.

If you ever need to recreate App 3 from scratch, use [this link](https://github.com/settings/apps/new?name=jimhillr-reviewer-app&description=jimhillr+reviewer%3A+approves+only+what+its+written+rules+allow+%28forge+decision+0008%29&url=https%3A%2F%2Fgithub.com%2Fjimhillr%2Fmonorepo&public=false&webhook_active=true&webhook_url=https%3A%2F%2Fjimhillr-forge-reviewer.jim-hill-r.workers.dev%2Fv1%2Fwebhooks%2Fgithub&pull_requests=write&contents=read&checks=read&statuses=read&events[]=pull_request&events[]=check_suite&events[]=check_run).

After the gate App, the thread opens the ruleset MR (main requires `jimhillr/gate` from the gate App, and approvals are counted by the gate). Approve it as a credential change.

## Where secrets go

Each private key only as its holder Worker's secret `GITHUB_APP_KEY`, and later only in the broker's Secrets Store. The agent key only as `AGENT_KEY` on `jimhillr-secrets`, `JIMHILLR_AGENT_KEY` in the cloud environment and your password manager. Never in git, a GitHub secret, OpenTofu state, an env var, a chat or a note. The App IDs aren't secret and go in `forge/secrets.toml`.

## Verify

- Ask any thread to run the forge token check. It mints one token per App and shows each App's permissions and the one repository it can see, never a token value.
- github.com/settings/installations lists exactly the three Apps (and the infra Apps that already exist), each on `jimhillr/monorepo` only.

## Undo or rotate

- Rotate: on the App's page generate a new key, upload it as in step 3, then delete the old key on GitHub.
- Undo: on the App's page, **Advanced > Delete GitHub App**. Everything holding a token from it stops within an hour.
