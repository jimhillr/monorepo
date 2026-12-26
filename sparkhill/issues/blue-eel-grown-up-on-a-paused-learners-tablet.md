---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-26
---

Let a guardian end a paused learner's session from the tablet itself after a reload. A running tablet ends the session once the Worker says the learner is paused, but after a reload it has no token to ask with. When the guardian then presses **Grown-up** and signs in, `start_up` in [learner_session.rs](../blue_eel/src/components/learner_session.rs) looks for the learner in the Worker's session page, which leaves out paused learners ([sessions.rs](../blue_eel_manage_worker/src/sessions.rs) `page`), so it says "Only one of Robin's guardians can turn guardian features back on" to one of Robin's guardians and stays locked until the time is up. Done means: a guardian of a paused learner who signs in there gets the session ended (or their features back), with a test, and anyone else's sign-in, which the Worker also answers with a 403 or a 404, still never ends or unlocks it.
