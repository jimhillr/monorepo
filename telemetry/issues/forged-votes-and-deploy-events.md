---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

AR-14 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). `POST /event` is open by design, so anyone can post `feedback` votes (one a second per address) that decide Bear Down's A/B verdict, and a `deploy` event for any project and commit. Accept `deploy` only with a verified CI OIDC token (the check `forge/merger/src/oidc.rs` already has), and in `standards/scripts/feedback.sh` (or its Rust port) cap votes per address per game per week before the summary counts them and print how many were dropped; that needs a salted, daily-rotated hash of the address in the event, so update the README, `docs/threat.toml` and the privacy note first and ask Jim if keeping that hash is acceptable. $0.
