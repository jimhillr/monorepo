---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 3: move holders to the new hosts"
order: 100
added: 2026-12-12
---

Move secret management's remaining callers to `https://secrets.jimhillr.com` and turn off `workers_dev = true` once `HUM-Q64Z` ([secrets-custom-domain-allowlist](../../issues/human/secrets-custom-domain-allowlist.md)) is done: `SECRETS` in `chores/src/creds.rs`, `forge/docs/runbooks/jimhillr-environment.md`, the `secrets_admin` Access app primary domain in `infra/src/stacks/mod.rs` (keeping the same AUD), `secrets/docs/threat.toml`, and `workers_dev = false` in `secrets/service/wrangler.toml`. Browser approval URLs (`POST /device/start` -> `https://secrets.jimhillr.com/admin/approve`), `verify_same_origin` fallback, `DEPLOY_URL`, and the browser approval / Gemini runbooks already use `https://secrets.jimhillr.com`. Every session's forge tokens depend on `allowed_hosts` and the Claude network secret, so `SECRETS` and `workers_dev = true` stay until Jim reports `HUM-Q64Z` done. [Plan](../../infra/docs/plans/2026-12-workers-dev-off.md).
