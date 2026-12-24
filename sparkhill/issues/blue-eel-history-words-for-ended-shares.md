---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Give two history events words a guardian would understand on a learner's Data page. The Worker's daily sweep writes `grant_expired` and `grant_request_dropped` ([retention.rs](../blue_eel_manage_worker/src/retention.rs)), but `event_words` in [learner_data.rs](../blue_eel/src/components/learner_data.rs) has no words for them, so the page says "Blue Eel grant expired" and "Blue Eel grant request dropped". Say, for example, "Blue Eel ended a share of this learner on its end date" and "Blue Eel ended a request nobody answered", and add both to `history_events_have_words_of_their_own` in [flow_tests.rs](../blue_eel/src/components/learner_data/flow_tests.rs).
