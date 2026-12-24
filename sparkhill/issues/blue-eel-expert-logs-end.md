---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Self-serve deletion (risk 0004)"
order: 36
added: 2026-12-23
---

Give the experts' logs an end date, as the learner history has (three years). `blue_eel_access_history`, `blue_eel_flag_history`, `blue_eel_feedback_history` and `blue_eel_tracings_history` hold account IDs, never names or emails, and are append-only for good, so an ID stays in them after its account is erased; the privacy page says so (PRIV-304). The first two are hash-chained in `auth_sdk_authz`, so ending their oldest rows needs a new starting hash there.
