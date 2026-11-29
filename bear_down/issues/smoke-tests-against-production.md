---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

No eval checks that the live page renders: the cd evals in `evals.toml` only fetch `/rooting.json`, so a broken wasm bundle, a CSP that blocks it, or a JSON format the page can't parse would all pass. The web tests already tag four tests `@smoke`, but `cloudflare/mise.toml` sets no `SMOKE_DIR` and `web/playwright.config.ts` doesn't read `BASE_URL`, so `evals.sh smoke` never runs them ([evals.md](../../standards/docs/evals.md), "After deploy"; cookbook/cloudflare is the model). Wire both up and give the smoke tests' `playwright` evals the `cd` stage. Found by the [live-ux audit](../docs/audits/2026-11-29-bear_down-live-ux.md).
