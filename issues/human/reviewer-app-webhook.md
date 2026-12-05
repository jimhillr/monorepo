---
added: 2026-12-05
unblocks: automatic approval of safe Dependabot and product-plane agent PRs (forge decision 0008)
runbook: standards/docs/runbooks/reviewer-app-webhook.md
---

## Requirement

GitHub isn't sending events to the reviewer. Its Worker logs show one webhook ever (2026-12-03 21:38 UTC, before its secrets were set) and none since, though many PRs changed. On the [`jimhillr-reviewer-app` settings](https://github.com/settings/apps/jimhillr-reviewer-app):

1. **General > Webhook**: tick **Active**, set the URL to `https://jimhillr-forge-reviewer.jim-hill-r.workers.dev/v1/webhooks/github`, and paste the same secret that is in the Worker's `GITHUB_WEBHOOK_SECRET` (if you don't have it saved, make a new one and set both).
2. **Permissions & events > Subscribe to events**: tick **Pull request**, **Check suite** and **Check run**. Save.
3. **Install App**: check it is installed on `jimhillr/monorepo`.
4. **Advanced > Recent Deliveries**: the next delivery should show `200`. A `401` means the secrets differ.

Then tell any thread "reviewer webhook on". It reads the Worker's dry-run decisions and opens the one-line PR that sets `DRY_RUN = "0"`.

## Why it can't be automated

Only the account owner can change a GitHub App's webhook, events and installation, and agents never hold the App's key or webhook secret.

## Runbook

[Turn on the jimhillr-reviewer-app webhook](../../standards/docs/runbooks/reviewer-app-webhook.md)
