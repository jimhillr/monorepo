---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Account IDs, not emails (standards 0056)"
order: 50
added: 2026-12-24
---

Step 3 of [standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md), at least 7 days after [step 2](blue-eel-emails-2-stop.md) has all the traffic. A migration on its own, with no code: remove `email` from `blue_eel_appointments`, `blue_eel_access_grants` and `blue_eel_adult_seen`, and from the kept copies in `src/closing/tables.rs`.

Follow [zero-downtime deploys](../../deploy/docs/zero-downtime.md) (ZDD-001, 002, 008 to 011). The `retired_` copy leaves the addresses out, and `down` brings the columns back empty, as the decision says. Then take the entries out of `standards/email-columns.toml`, and purge the copies 30 days later.
