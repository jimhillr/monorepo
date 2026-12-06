---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel management app / Phase 1: shared token check"
order: 10
added: 2026-12-06
---

Move Cookbook's Auth0 access-token check (`cookbook/manage_worker/src/token.rs` and `webcrypto.rs`, with its tests) into a shared library crate so Blue Eel's management app Worker reuses one copy; Cookbook's Worker uses it unchanged and its e2e test still passes. Design section 1 of the [plan](../docs/plans/2026-12-blue-eel-management-app.md).
