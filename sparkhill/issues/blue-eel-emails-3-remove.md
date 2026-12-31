---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Account IDs, not emails (standards 0056)"
order: 50
added: 2026-12-24
---

Step 3 of [standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md), at least 7 days after [no code names the columns](blue-eel-emails-2-stop.md). A migration on its own, with no code: remove `email` from `blue_eel_appointments`, `blue_eel_access_grants` and `blue_eel_adult_seen`, and take it out of the rows in `blue_eel_parked_access` that a version from before 2027 set aside.

Follow [zero-downtime deploys](../../deploy/docs/zero-downtime.md) (ZDD-001, 002, 008 to 011). The `retired_` copy leaves the addresses out, and `down` brings the columns back empty, as the decision says. Then purge the copies 30 days later, and take the entries out of the list that [the email columns check](../../chores/issues/email-columns-check.md) makes, if it is there by then.

After it is live, the [learner notice](../docs/privacy/learner-notice.toml) stops naming the emails on a share and with the last sign-in. Until then it says more than Blue Eel does, since rows from before 2026-12-31 may still hold one. New words raise its version, so every guardian agrees again ([AGR-103](../../standards/docs/agreements.md)): put them in with the next change that needs it.
