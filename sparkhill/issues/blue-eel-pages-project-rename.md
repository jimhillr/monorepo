---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-06
---

Finish Jim's rename (2026-12-06: "I think it is safe to rename this blue eel instead of webapp across the board for clarity") on the live side. The code moved to `sparkhill/blue_eel` and `sparkhill/blue_eel_cloudflare`, but the deployed Pages project is still `jimhillr-sparkhill-webapp` (served at <https://jimhillr-sparkhill-webapp.pages.dev>, set in `blue_eel_cloudflare/wrangler.toml`) and `infra` still knows it as `sparkhill_webapp` (`infra/src/stacks/mod.rs`). Renaming it to `jimhillr-blue-eel` (FT-006) means a new Pages project, moving the custom domain <https://blue.eel.education> to it, changing the infra key without destroying the live project first, updating every link to the old URL (user guide, the tracing labelling runbook the domain experts use, evals, threat model), and retiring the old project in `standards/resources.toml` with Jim's approval (`needs-human`, "Retire what you rename" in AGENTS.md). Check the name first ([name check](../../standards/docs/name-check.md)).
