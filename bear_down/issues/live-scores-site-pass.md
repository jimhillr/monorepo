---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-13
---

Phase 3 of the [product API access plan](../../cost/docs/plans/2026-12-product-api-access.md) ([cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)), first work after PR [#1536](https://github.com/jimhillr/monorepo/pull/1536) deploys: `bear-down-live.jimhillr.com` answers anyone with a script, which is the free substitute feed BALLDONTLIE's [terms](https://www.balldontlie.io/terms) (section 6) forbid. Redeploy [live/](../live/) as `jimhillr-bear-down-api` at `api.bear-down.jimhillr.com` (`nested_worker_host("api.bear-down", "bear-down-api")` in infra's zones.rs, SUB-002), add `POST /v1/pass` and the site pass from `pay_gate` (needs [pay-gate-site-pass](../../pay/issues/pay-gate-site-pass.md)), serve the scoreboard at `/v1/live/scoreboard.json` only with a valid pass (403 `site_only` otherwise), and make the page run an invisible Turnstile widget and send the pass. The Turnstile widget and the pass keys are made in `infra` as declared secrets (credential change, Jim's second approval); add Turnstile to the tech radar as first used here. Update the threat model, isolation guide, privacy page (Turnstile line) and user guide; then retire `bear-down-live.jimhillr.com` and the old Worker in [resources.toml](../../standards/resources.toml) (`needs-human`). $0, about 2 to 3 sessions.
