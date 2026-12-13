---
kind: todo
priority: priority
tags: [agent-generated]
epic: Live scores site pass
order: 10
added: 2026-12-13
---

Step 2 of gating the live scoreboard ([cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)); step 1, the `pay_gate` crate and the Worker's `POST /v1/pass` and `/v1/live/scoreboard.json`, landed with the pass keys made and kept by the Durable Object, so only the Turnstile secret is a credential. Add a `turnstile-widget` mint kind to `infra mint` (`infra/src/mint/`): with a short-lived token it makes from the bootstrap token holding only Account > Turnstile Sites Write (declared in the credential's `scopes`, deleted after use), create or update an invisible widget named `jimhillr-bear-down` for `bear-down.jimhillr.com`, put its secret in the `production` secret `BEAR_DOWN_TURNSTILE_SECRET_KEY` (rotation: the widget's `rotate_secret`), and print its public sitekey in the job summary to commit. Declare it in [infra/docs/secrets.toml](../../infra/docs/secrets.toml) and [secret-rotation.md](../../standards/docs/secret-rotation.md). Then pass the secret to the deploy step for `bear_down/live` only (`mise-projects.yml`, `push-main.yml`, `nightly-cd.yml`, like `SPARKHILL_AUTHZ_OPEN_KEY`) and have its deploy pipe it into the Worker secret `TURNSTILE_SECRET_KEY` (`wrangler secret put`, never a log). Add Turnstile to the tech radar as first used here, and its row to the [vendor register](../../reliability/docs/vendors.md) (the sign-in pass is the fallback seat). A credential change: Jim's second approval of the Infra Mint run. $0, about 1 session.
