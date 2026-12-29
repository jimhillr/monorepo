---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-29
---

Retire the billing credentials nothing reads since the daily billing check moved to the job engine and dropped PostHog and GitHub ([cost decision 0002](../../cost/docs/decisions/0002-vendor-budgets.md#amendment-2026-12-29-only-cloudflares-bill-is-read-daily)). They only read, but a key nobody uses is a key nobody would miss.

1. **`jimhillr-billing-read`** at Cloudflare: remove the `cloudflare-billing-read` credential from [secrets.toml](../docs/secrets.toml), so Infra Mint stops renewing it, then delete the token and the `infra` environment's `CLOUDFLARE_BILLING_READ_TOKEN`. The job engine has its own, `jimhillr-operate-jobs-billing-check`, which stays.
2. **`jimhillr-billing-read`** at PostHog: delete the personal API key and the `infra` environment's `POSTHOG_BILLING_READ_KEY`. Only Jim can do this one, so it needs a human task.

This is a credential change, so Jim approves it. Then remove both from [threat.toml](../../standards/docs/threat.toml), [secret-rotation.md](../../standards/docs/secret-rotation.md) and `standards/settings.toml` (`rotate-posthog-billing-read-key`), and delete the [runbook](../../standards/docs/runbooks/billing-read-credentials.md). $0.
