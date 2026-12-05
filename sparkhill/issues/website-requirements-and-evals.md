---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The Spark Hill website is live at jimhillr-sparkhill.pages.dev but has no requirements or evals: `docs/requirements.md` says "The Perseus website has no requirements yet", `evals.toml` covers only Blue Eel, and `cloudflare/mise.toml` sets no `SMOKE_DIR`, so nothing checks the deployed site after a deploy. Its e2e tests (`website/e2e/home.spec.ts`: loads with no errors, section links land, phone nav, 404 with a way home) already describe what it promises. Add requirements for them (with the Contact Us link to Nextdoor and the security headers), evals that read the e2e report in ci and run `@smoke` and http evals against the live site in cd, and an eval coverage figure for the website. New musts need Jim's review. Found by the [docs-truth audit](../docs/audits/2026-11-29-docs-docs-truth.md).
