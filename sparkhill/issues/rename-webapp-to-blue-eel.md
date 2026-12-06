---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-06
---

Jim, 2026-12-06: "I think it is safe to rename this blue eel instead of webapp across the board for clarity." Rename `sparkhill/webapp` to `sparkhill/blue_eel` and `sparkhill/webapp_cloudflare` to `sparkhill/blue_eel_cloudflare`, with their crate names (`sparkhill_webapp` to `blue_eel`), mise config roots, CI paths, dependabot entries, evals, docs and links, in one PR that touches nothing else (it collides with any open Blue Eel PR, so land it when none is open). Renaming the deployed Pages project (`jimhillr-sparkhill-webapp` to `jimhillr-blue-eel`, FT-006) is a resource rename: retire the old one in `standards/resources.toml` with Jim's approval (`needs-human`, "Retire what you rename" in AGENTS.md) and check the name first ([name check](../../standards/docs/name-check.md)); the docs and the domain experts' links change with it.
