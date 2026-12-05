# Turn on the jimhillr-reviewer-app webhook

- **Kind:** on demand (when the reviewer Worker's logs show no GitHub webhooks)
- **Status:** open ([issues/human/reviewer-app-webhook.md](../../../issues/human/reviewer-app-webhook.md))
- **Time:** about 10 minutes
- **Cost:** $0 (Workers Free requests; a webhook per PR event is far under the 100,000 a day)

## What it's for

The reviewer (`jimhillr-forge-reviewer`, [forge/reviewer](../../../forge/reviewer/README.md), [forge decision 0008](../../../forge/docs/decisions/0008-reviewer-runner-and-private-github.md)) approves safe Dependabot bumps and product-plane agent PRs only when GitHub sends it `pull_request`, `check_suite` and `check_run` events. Without the App's webhook it sees nothing, so every PR waits for Jim. This is steps 1, 2, 4 and 6 of App 3 in the [GitHub Apps runbook](../../../forge/docs/runbooks/github-apps.md#app-3-jimhillr-reviewer).

## Why a person

Only the account owner can change a GitHub App's webhook, events and installation, and agents never hold the App's key or webhook secret.

## Before you start

- Signed in to GitHub as `jimhillr`, and to the Cloudflare dashboard.
- The `jimhillr-forge-reviewer` Worker deployed (it is, since 2026-12-03).

## Steps

1. Open the [`jimhillr-reviewer-app` settings](https://github.com/settings/apps/jimhillr-reviewer-app), **General > Webhook**.
2. Tick **Active**. Set **Webhook URL** to `https://jimhillr-forge-reviewer.jim-hill-r.workers.dev/v1/webhooks/github`.
3. Into **Webhook secret**, paste the value saved as "jimhillr reviewer webhook secret" in your password manager. If you don't have it, make a new 40+ character one, save it there, and also set it as the Worker's `GITHUB_WEBHOOK_SECRET` (Cloudflare dashboard > **Workers & Pages > jimhillr-forge-reviewer > Settings > Variables and Secrets**, type Secret, then **Deploy**). Save the App page.
4. **Permissions & events > Subscribe to events**: tick **Pull request**, **Check suite** and **Check run**. Save.
5. **Install App**: check it is installed on `jimhillr/monorepo` only.

## Where secrets go

The webhook secret only as the Worker secret `GITHUB_WEBHOOK_SECRET`, in the App's webhook settings and in your password manager. Never in git, OpenTofu state, a chat or a note.

## Verify

**Advanced > Recent Deliveries** on the App page shows the next delivery with `200`. A `401` means the App's secret and the Worker's differ; a `503` means a Worker secret is missing. Then tell any thread "reviewer webhook on": it reads the Worker's dry-run decisions and opens the one-line PR that sets `DRY_RUN = "0"`.

## Undo or rotate

Untick **Active** to stop the reviewer at once (PRs then wait for Jim). To rotate, set a new secret on the App and the Worker together, as in step 3.
