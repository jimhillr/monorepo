---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-03
---

Replace the static bearer token on `POST /v1/sweep` in [`forge/reviewer/src/glue.rs`](../../reviewer/src/glue.rs) with Zero-Trust auth (0 static secrets, 0 extra Cron Triggers, `$0/mo`) per [forge roadmap](../roadmap.md) and [forge decision 0008](../decisions/0008-reviewer-runner-and-private-github.md):

1. **Cron fallback via Cloudflare Service Binding (`[[services]]`):** Add a Service Binding in [`forge/merger/wrangler.toml`](../../merger/wrangler.toml) targeting `jimhillr-forge-reviewer`, expose an internal-only sweep route/entrypoint on `forge/reviewer` (unreachable on the public internet), and trigger it from `forge/merger`'s existing cron.
2. **Manual operator sweeps via Cloudflare Access:** Add an Access application and policy in `infra` covering public `POST /v1/sweep` on `jimhillr-forge-reviewer` (note: touching `cloudflare_zero_trust_access_*` resources requires `credential-change` and Jim's second approval under [decision 0010](../../../standards/docs/decisions/0010-credential-second-approval.md)), and verify `Cf-Access-Jwt-Assertion` against the Access team JWKS inside `forge/reviewer`, failing closed on missing, expired, or wrong-audience tokens.
3. **Remove static sweep secrets:** Delete `SWEEP_SECRET` and the `GITHUB_WEBHOOK_SECRET` bearer fallback from [`forge/reviewer/src/glue.rs`](../../reviewer/src/glue.rs), [`forge/reviewer/wrangler.toml`](../../reviewer/wrangler.toml), [`forge/reviewer/README.md`](../../reviewer/README.md), and [`forge/docs/runbooks/github-apps.md`](../runbooks/github-apps.md#app-3-jimhillr-reviewer) so `GITHUB_WEBHOOK_SECRET` is used exclusively for GitHub webhook HMAC (`X-Hub-Signature-256`) and never saved by a human.
4. **Tests:** Add unit tests for `Cf-Access-Jwt-Assertion` JWKS validation (valid, expired, bad audience, missing header) and internal Service Binding sweep dispatch.
