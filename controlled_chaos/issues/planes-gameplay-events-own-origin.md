---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Send the web build's gameplay and panic events (CHAOS-006, `src/telemetry.rs`) to controlled_chaos's own origin instead of the shared `telemetry` Worker, then drop `jimhillr-telemetry.jim-hill-r.workers.dev` from `web/_headers` `connect-src` and update CHAOS-006's wording and its eval. Use the library or endpoint shape `telemetry/issues/planes-decide-telemetry-plane.md` settles (wait for it), keeping the same privacy rules (no ids, DNT and GPC dropped, synthetic traffic ignored). Planes rules 1 to 3, `standards/docs/planes.md`. Found by the [planes actor](../../standards/docs/audits/2026-11-29-planes-pattern-drift.md#2-controlled_chaos-sends-gameplay-events-to-the-shared-worker).
