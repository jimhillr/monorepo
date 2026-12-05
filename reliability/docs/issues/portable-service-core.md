---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "reliability / Phase 5: ports"
order: 20
added: 2026-11-29
---

Pilot the port for our services (row 3 of reliability/docs/vendors.md) on one small dev-plane Worker: split it into a plain Rust HTTP core, with storage and time passed in, and a thin Workers adapter, then build the same core as a native binary and run its tests against both. Write up what the split cost and whether it should become a rule in standards/docs/rust.md.
