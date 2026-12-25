---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Expert feedback / Phase 5: on the feedback platform"
order: 50
added: 2026-12-22
---

Once phases 1 to 4 have run with real experts, move what Blue Eel built for them onto the shared feedback platform ([plan](../../standards/docs/plans/2026-11-user-feedback.md), decision 0020): libraries each product mounts, with its own data and its own admin area ([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) item 7), so Cookbook and Bear Down can have expert reviewers too. Blue Eel's experts are the plan's "app manager" role: signed in through the product's own Auth0, sending to the product's own inbox. Move the note, question and answer types and their checks into `feedback/model` (built) and the Worker handlers into `feedback/worker`, keeping Blue Eel's tables and wire shapes so no data moves. Blue Eel then depends on the crates with no change its experts can see. Help, the user form and support are already on the platform (user feedback phase 6, 2026-12-24). About 2 sessions, $0.
