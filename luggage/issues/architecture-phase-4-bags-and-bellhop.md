---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Architecture / Phase 4: Bags"
order: 50
added: 2026-12-07
---

Build `luggage_bag` (grants, bags, the two half-keys, receipts), the bellhop as a library with a thin Worker adapter (relay, gatekeeper, receipt log), recipient identity from keys published at the recipient's own web address, and trolley for recipients' services ([architecture plan](../docs/plans/2026-12-architecture.md#6-sharing-grants-bags-and-the-gatekeeper), [decision 0002](../docs/decisions/0002-sharing-by-sealed-bags.md)). The bellhop's grant rows need a small runtime database: write the decision that says why files can't do it, and use the [SQLite store port](../../reliability/issues/sqlite-store-port.md) if it exists by then. First recipient is one of our own services. Update [threat.toml](../docs/threat.toml) with the bellhop's surface, headers and secrets, and redo models 3 and 4 of [threat.md](../docs/threat.md). The consent screen follows LUGG-206 word for word. Evals for LUGG-201 to 207 and 210 (revoke and delete now). Needs phase 3. Waits until Jim clears it: only phases 0 and 1 are off hold (Jim, 2026-12-08).
