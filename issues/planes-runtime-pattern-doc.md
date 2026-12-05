---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Add a "Running code stays on its own origin" section to `standards/docs/planes.md` that names the pattern the rules imply: a product's pages call only their own origin and approved vendors listed in its `docs/cost.toml`; its own Worker or Pages Function does the work with a shared-plane library and keeps data as its tenant in `jimhillr-products` (decision 0021); whatever the dev plane needs, it pulls (read-only token, export, scheduled job). List the patterns it replaces (a shared Worker on another origin, a central Worker behind a service binding, a product writing to the forge or posting to pane) with the example of each. Link the athenaeum note on information hiding. Found by the [planes actor](../standards/docs/audits/2026-11-29-planes-pattern-drift.md#1-the-pattern-isnt-written-down).
