---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Workers off workers.dev / Phase 3: move holders to the new hosts"
order: 30
added: 2026-12-12
---

Point every caller of the telemetry Worker at `https://telemetry.jimhillr.com` once infra phase 2 lands: `DEPLOY_URL` in [mise.toml](../mise.toml), the README and threat model here, `TELEMETRY_URL`, the privacy text and the Playwright test in `bear_down/web`, `ENDPOINT` and the CSP `connect-src` in `controlled_chaos` (`src/telemetry.rs`, `web/_headers`), and both apps' evals and user guides. Keep the old URL in the CSP until the Worker turns `workers.dev` off (phase 4). [Plan](../../infra/docs/plans/2026-12-workers-dev-off.md).
