---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

SPRK-017 (must) has one production eval, `sharing-no-device-routes-live`, and it only checks that a route retired on 2026-12-22 (`/api/learner/grants`) answers 404. Nothing after deploy checks the sharing promise itself: that `/api/grants` stays closed while `LEARNER_SHARING` is off (live on 2026-12-23: 503 "sharing a learner isn't open yet"), and once it is on, that it refuses a call with no token. Add a cd `http` eval for `/api/grants` on `blue_eel_manage_worker` that expects the off answer now, with a comment saying to change it to 401 in the PR that turns sharing on, and retire `sharing-no-device-routes-live` once the old route has been gone a month. Found by the blueeel actor ([report](../docs/audits/2026-12-23-blueeel-requirements-reality.md)).
