---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
epic: "deploy / Phase 3"
order: 30
---

# Phase 3: gradual Workers deploys and barrier-aware rollback

Deploy Workers at 10% for 5 minutes, with smoke tests and the Workers observability error rate, then at 100%. Read `zdd.json` from each artifact. Never auto-roll back across a rollback barrier: pin and page Jim instead. Record a D1 Time Travel bookmark before every contract migration. Conformance case 11.

[deploy/service](../../service/README.md) knows no barriers yet. Two rules change there: `run.rs` always goes back after a failed smoke test, and `target.rs` (`want`) always skips to the newest commit. With a barrier it must pin instead of going back, and must deploy the commits on each side of it one by one.
