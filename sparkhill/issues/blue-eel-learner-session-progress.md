---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 1: adults and learners"
order: 17
added: 2026-12-13
---

In a learner session ([decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 4, [blue_eel/src/learner_session.rs](../blue_eel/src/learner_session.rs)), keep the practice under the learner who tapped their picture, not under whatever **Student** the settings panel last named: key the device's progress, place and modes by the learner's ID while a session runs, so two learners sharing a tablet never mix. A render test and an e2e test that two sessions for two learners keep their own progress. Level 1 sync (phase 2) builds on the same key. Then, once the [sign-in strength](blue-eel-learner-session-sign-in-strength.md) choice is made, check in a debug build against the live tenant that Guardian sign-in (client ID `n9xLJ1kQfqMVt7KJknTYv0FfMRf67qfE`, set 2026-12-14) asks for the password, comes back to Blue Eel with a token, and that Auth0's logout returns to the site, and set `ON` in `learner_session.rs` to `true` in a `needs-human` PR. The lawyer review (HUM-EQXE) is pending, not blocking (Jim, 2026-12-14).
