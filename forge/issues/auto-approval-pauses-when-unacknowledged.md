---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

AR-09 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). [Decision 0014](../../standards/docs/decisions/0014-faster-pr-approvals.md) allows auto-approval because Jim reads every merged PR afterwards on pane's Acknowledge page, but acknowledgements live in one browser's `localStorage` (`pane/model/src/acks.rs`), so nothing records them or notices when they stop. Keep acknowledgements where the reviewer can read them (a data branch written through pane, the way claims are kept), and have the reviewer stop approving while more than 20 auto-approved landings, or any older than 48 hours, are unacknowledged, saying so on the PR. Builds on [sync-acknowledgements-across-devices](../../pane/issues/sync-acknowledgements-across-devices.md). $0.
