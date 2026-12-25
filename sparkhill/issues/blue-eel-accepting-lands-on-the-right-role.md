---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Take a person who accepts something on `/join` to a page their role has. Two faults: (1) accepting a share link always opens `/shared-learners` ([join/grants.rs](../blue_eel/src/pages/join/grants.rs)), which is the experts' page, so a teacher who just accepted sees **Ask to join** instead of **My class**, where the share is; pick the page from the share's kind. (2) Accepting a guardian invitation saves the role as `"guardian"` ([join.rs](../blue_eel/src/pages/join.rs)), while `Actor::pick` in [actor.rs](../blue_eel/src/actor.rs) compares with `"Guardian"`, so an expert or the admin who accepts keeps the Expert left bar, without My learners in it; the tests in `join/flow_tests.rs` assert the lowercase word, so they pass. Use the role's own constant in both places and test an expert and a teacher accepting. Do it before `learner_sharing` goes on for everyone. Found by the blueeel actor ([report](../docs/audits/2026-12-24-blueeel-user-docs.md)).
