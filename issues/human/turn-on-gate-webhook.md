---
id: HUM-HAH0
added: 2026-12-08
unblocks: an approved, green pull request landing within 60 seconds (forge/issues/gate-webhook-landing.md)
runbook: standards/docs/runbooks/gate-webhook.md
---

## Requirement

Make a webhook secret, put it in the merger Worker's secret `GITHUB_WEBHOOK_SECRET`, and turn on the `jimhillr-gate` App's webhook to `https://jimhillr-forge-merger.jim-hill-r.workers.dev/v1/webhooks/github` with Pull request, Pull request review and Check run events. Then set a second random value as the secret `SWEEP_SECRET` on both `jimhillr-forge-merger` and `jimhillr-forge-reviewer`, so the merger can ask the reviewer bot to sweep every 10 minutes. Jim, 2026-12-08: "It should merge within 60 seconds."

## Why it can't be automated

The secret is a credential that only Jim may make, and only he can edit the App's settings and the Worker's secrets.

## Runbook

[Turn on the merge gate's GitHub webhook](../../standards/docs/runbooks/gate-webhook.md)
