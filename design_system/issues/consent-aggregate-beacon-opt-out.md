---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Consent / Phase 7: aggregate beacons"
order: 70
added: 2026-12-05
---

Skip the Cloudflare Web Analytics beacon and the `telemetry` Worker's beacons under Global Privacy Control or Do Not Track, and switch them off from the "Privacy choices" toggle, on cahokia, cookbook, controlled_chaos, the sparkhill site and the preview. List them as `measurement` with `exempt = "aggregate"`. [Decision 0001](../docs/decisions/0001-privacy-and-consent.md) point 6.
