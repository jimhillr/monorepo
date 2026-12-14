---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel management app / Phase 5: tracing uploads"
order: 50
added: 2026-12-06
---

Let experts upload labelled tracing files saved in `compare` mode; the Worker checks each against `sparkhill_tracing`'s labelled format and a size limit, refuses any extra field (adults only, no names), and stores it in Blue Eel's own `jimhillr-blue-eel` database through `product_db`. Builds on the feedback tables (phase 4, [`src/feedback.rs`](../blue_eel_manage_worker/src/feedback.rs)). Design sections 4 and 6 of the [plan](../docs/plans/2026-12-blue-eel-management-app.md).
