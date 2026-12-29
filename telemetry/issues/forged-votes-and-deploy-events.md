---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

AR-14 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). `POST /event` is open by design, so anyone can post a `deploy` event for any project and commit. Accept `deploy` only with a verified CI OIDC token (the check `forge/merger/src/oidc.rs` already has). Forged votes, the other half of AR-14, no longer matter here: Bear Down has kept its own feedback since 2026-12-24 (BEAR-T5), and the export that read votes from this Worker was retired on 2026-12-29. $0.
