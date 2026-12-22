---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-22
---

The Spark Hill website's requirements (SPRK-019 to SPRK-023) are checked after each deploy only by `http` evals, which read the exported HTML and headers but don't show the page works in a browser. Run its Playwright tests against the live site too: tag the home page, contact and wrong-address tests in `website/e2e/home.spec.ts` with `@smoke` and their `@req:SPRK-0nn`, have `website/playwright.config.ts` read `BASE_URL` (no local server, keep video, screenshot and trace, as `blue_eel/playwright.config.ts` does), set `SMOKE_DIR = "../website"` in `cloudflare/mise.toml`, and add `cd` to the matching `playwright` evals in `evals.toml` ("After deploy" in [standards/docs/evals.md](../../standards/docs/evals.md)).
