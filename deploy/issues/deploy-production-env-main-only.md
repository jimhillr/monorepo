---
kind: fix
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-05 auto-merge-bypassed-gate
order: 55
added: 2026-12-05
---

Incident: [2026-12-05 auto-merge bypassed the gate](../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md). Plan: [break-glass DR plan](../../reliability/docs/plans/2026-12-break-glass-dr.md).

Push Main CI/CD now refuses a ref that isn't on main unless it is an approved break-glass (the `guard` job, `chores deploy-ref`). But a run started by `workflow_dispatch` on another branch runs that branch's copy of the workflow, which can leave the guard out, and the Cloudflare deploy secrets are repository secrets, so that copy still gets them. Anyone who can push a branch could deploy it live.

Close it: give the `production` environment a deployment branch policy of `main` only, managed in infra's github stack (decision 0007) if the provider can express it without touching the `infra-credentials` environment, and move `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` from repository secrets to `production` environment secrets (a human task with a runbook: secret values never go in state). Check every workflow that deploys (push-main, nightly-cd, pane-redeploy, tofu-state-deploy and infra) still gets its secrets, and that PR CI, which never deploys, needs none.

It also blocks the live Stripe key: with the token on every branch, a branch could deploy a sponsor Worker that sends `STRIPE_PORTAL_KEY` elsewhere ([sponsor secrets audit](../../sponsor/docs/secrets-audit.md), risk R7).

Done when a dispatch of Push Main CI/CD on a branch other than main can't read the deploy secrets, and main's runs still deploy.
