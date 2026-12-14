---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-13
---

Add a Playwright test that shares a learner end to end (sparkhill decision 0005, SPRK-017): Blue Eel under `dx serve` and the management Worker under `wrangler dev` with `LEARNER_SHARING = "on"` and LEARNER_ORIGINS set to the dev origin, an appointed expert in the local D1, then share from the settings panel, trace a letter, and check the Worker kept the count and drawing and that no request carried the learner's name; then Stop sharing and check everything is gone. Reuse [privacy.spec.ts](../blue_eel/e2e/privacy.spec.ts) and the Worker's [e2e.rs](../blue_eel_manage_worker/tests/e2e.rs) setup.
