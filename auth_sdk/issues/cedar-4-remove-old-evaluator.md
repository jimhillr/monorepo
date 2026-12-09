---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Cedar engine / Phase 4: remove the old evaluator"
order: 40
added: 2026-12-09
---

Once no app uses the SpiceDB-style `.zed` evaluator in `auth_sdk_authz`, remove it and its tests, update decision 0001 and 0002's references to `.zed`, and delete `auth_sdk/spikes/cedar_worker` with its Dependabot entry. Needs phase 3. Design: [auth_sdk decision 0003](../docs/decisions/0003-cedar-spike.md) Migration.
