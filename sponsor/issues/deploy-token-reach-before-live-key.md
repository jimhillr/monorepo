---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 47
added: 2026-12-19
---

From the [secrets actor's decision-drift audit](../docs/audits/2026-12-19-secrets-decision-drift.md) (finding 2). [iam decision 0002](../../iam/docs/decisions/0002-deploy-token-per-project.md) gives each project its own deploy token, but `cloudflare-deploy-sponsor` in [infra/docs/secrets.toml](../../infra/docs/secrets.toml) is `active = false`: Cloudflare has no per-Worker token scope yet ([deploy-token-activate.md](../../iam/issues/deploy-token-activate.md)). Until then every Worker project's deploy job (bear_down, cookbook, forge, pane, secrets, sparkhill, telemetry) holds the shared `jimhillr-deploy` token, which can redeploy `jimhillr-sponsor` with code that sends `STRIPE_PORTAL_KEY` elsewhere. [secrets-audit.md](../docs/secrets-audit.md) lists that token as the one path and calls it closed because it is main-only, and [live-readiness.md](../docs/live-readiness.md) G8 and [threat.md](../docs/threat.md) R7 don't mention the shared reach. Write it into all three, then ask Jim one question before the live key: wait for a per-Worker scope, or accept the shared token for now (main-only, reviewed deploys) with the reason recorded in R7. Done when the three docs say which, with Jim's answer quoted. $0.
