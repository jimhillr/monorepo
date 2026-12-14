---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 1: adults and learners"
order: 17
added: 2026-12-13
---

In a learner session ([decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 4, [blue_eel/src/learner_session.rs](../blue_eel/src/learner_session.rs)), keep the practice under the learner who tapped their picture, not under whatever **Student** the settings panel last named: key the device's progress, place and modes by the learner's ID while a session runs, so two learners sharing a tablet never mix. A render test and an e2e test that two sessions for two learners keep their own progress. Level 1 sync (phase 2) builds on the same key.
