---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Cued MVP / Phase 5: Safe to open"
order: 140
blocked_by: [cued/issues/mvp-privacy-export-delete.md, cued/issues/mvp-limits-and-agreement.md]
added: 2026-12-31
---

Put Cued live at `cued.jimhillr.com`: Cued's application and API at Auth0 as code, with the application's ID in [session.rs](../web/src/session.rs), the host as code ([subdomains](../../standards/docs/subdomains.md), [infra](../../infra/AGENTS.md)), the Worker, database and deploy from `main` ([deploy](../../deploy/AGENTS.md)), production evals for every `must` requirement (correct the paths in [evals.toml](../evals.toml); CUED-001 to CUED-008, CUED-010, CUED-011, CUED-013 and CUED-014 are behind sign-in, where no test account signs in live, so each gets a `human-check`), and the live checks (headers, CSP, TLS). Then move `phase` to `preview` in [project.toml](../docs/project.toml) in a `needs-human` PR that lists gates PH-301 to PH-307 with their evidence ([product lifecycle](../../standards/docs/product-lifecycle.md#building-to-preview-the-first-real-users)); Jim approves that move. Delete the [starter watchlist files](../watchlist/) once Jim has added them to his own list in the app.
