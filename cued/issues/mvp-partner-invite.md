---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Cued MVP / Phase 4: Partners"
order: 80
blocked_by: [cued/issues/mvp-watchlist-and-watched.md]
added: 2026-12-31
---

Build pairing ([MVP plan](../docs/plans/2026-12-mvp.md#what-i-assumed), points 6 and 7): a signed-in person with no partner makes an invite link and sends it themselves; Cued sends no email and keeps no email. The link works once, for 7 days, for a signed-in person with no partner, and can be cancelled; only a hash of its secret is stored. Before making the link and before accepting it, the screen says exactly what the other person will see: the watchlist and everything watched. Either person can end sharing with one tap and a confirm, which ends the other's access at once and removes together-only marks and waiting suggestions between them. Limit links per account per day. Tests: a used, expired, cancelled and wrong link, a person who already has a partner, and that an ex-partner's read is refused.
