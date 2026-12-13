---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-13
---

Limit abuse of Blue Eel's learner routes before many learners share (sparkhill decision 0005, threat SPK-T9 in [threat.toml](../docs/threat.toml)): a per-key and per-IP rate limit on `/api/learner/grants` and `/api/learner/tracings` in [the Worker](../blue_eel_manage_worker/src/learners.rs) (the Workers rate limiting binding, free plan), and a Hide button on the management app's Learners page that lets an expert drop a learner themselves (deletes the grant, and the learner's data when it was the last, with a history row), which also covers a grown-up who cleared the browser and can no longer press Remove. Done when a test shows the limit refuses a flood and an expert can drop a learner.
