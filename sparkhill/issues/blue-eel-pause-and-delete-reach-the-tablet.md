---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Make Pause and Delete stop a learner session that is already running, or say what they really do. The [guide](../docs/user/blue-eel.md#how-to-see-save-or-delete-a-learners-data) says a running session "stops at once" on Pause and that Delete stops "any session running for them", and [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 4 says removing the learner ends the session at once. The Worker does refuse the session's next call ([sessions.rs](../blue_eel_manage_worker/src/sessions.rs) `check`), so nothing more is kept, but the clock in [learner_session.rs](../blue_eel/src/components/learner_session.rs) (`SessionBar`) only compares the time with `ends_at` and never asks the Worker. A second tablet therefore stays locked to that learner, picture and nickname showing, until the time runs out. Done means: the running tablet ends its session when the Worker says the learner is paused or gone (for example when a finished tracing is refused, plus one check every few minutes), with a test; or, if Jim prefers no extra calls, the guide says the tablet carries on until its time is up and that nothing more is kept. Found by the blueeel actor ([report](../docs/audits/2026-12-24-blueeel-user-docs.md)).
